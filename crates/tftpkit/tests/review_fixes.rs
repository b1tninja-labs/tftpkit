//! Regression tests for the findings of the 2026-12-05 adversarial review (ROADMAP rows
//! `tftp.replyable`, `tftp.hostile.amplify`, `tftp.client.receive`, `tftp.rollover`).
#![allow(clippy::field_reassign_with_default)]

mod common;

use common::addr;
use tftpkit::{
    ClientAction, ClientConfig, ClientEvent, ClientSession, FileError, Mode, Options, Outcome,
    Packet, Request, ServerAction, ServerConfig, ServerEvent, ServerSession,
};

fn rrq(opts: &[(&str, &str)]) -> Packet {
    let mut options = Options::new();
    for (n, v) in opts {
        options.push(n, *v);
    }
    Packet::Rrq(Request {
        filename: "f".into(),
        mode: Mode::Octet,
        options,
    })
}

fn sends(acts: &[ServerAction]) -> usize {
    acts.iter()
        .filter(|a| matches!(a, ServerAction::Send { .. }))
        .count()
}

/// An IPv4 peer seen through a dual-stack socket is `::ffff:a.b.c.d`; the IPv4 rules apply.
#[test]
fn ipv4_mapped_unusable_sources_are_refused() {
    for peer in [
        "[::ffff:255.255.255.255]:4000",
        "[::ffff:224.0.0.1]:4000",
        "[::ffff:0.0.0.0]:4000",
        "[::]:4000",
        "[ff02::1]:4000",
        "[::ffff:10.0.0.9]:0",
    ] {
        let (s, acts) = ServerSession::start(ServerConfig::default(), addr(peer), rrq(&[]));
        assert!(s.is_done(), "{peer}: {acts:?}");
        assert!(
            !acts.iter().any(|a| matches!(a, ServerAction::Open { .. })),
            "{peer}: {acts:?}"
        );
    }
    let (s, acts) = ServerSession::start(
        ServerConfig::default(),
        addr("[::ffff:10.0.0.9]:4000"),
        rrq(&[]),
    );
    assert!(!s.is_done());
    assert!(matches!(acts[0], ServerAction::Open { .. }));
}

/// A provider's error text is bounded, has no control characters (a NUL would make the packet
/// unencodable) and always yields an encodable ERROR.
#[test]
fn provider_error_text_is_bounded_and_encodable() {
    for text in ["bad\0msg".to_string(), "x".repeat(60_000), "é".repeat(500)] {
        let (mut s, _) =
            ServerSession::start(ServerConfig::default(), addr("10.0.0.2:4000"), rrq(&[]));
        let acts = s.handle(ServerEvent::FileFailed(FileError::Other(text.clone())));
        let sent: Vec<&Packet> = acts
            .iter()
            .filter_map(|a| match a {
                ServerAction::Send { packet, .. } => Some(packet),
                _ => None,
            })
            .collect();
        assert_eq!(sent.len(), 1, "{acts:?}");
        let wire = sent[0].encode().expect("an encodable ERROR");
        assert!(wire.len() <= 4 + 64 + 1, "{} octets", wire.len());
    }
}

fn client_in_dally() -> ClientSession {
    let (mut c, _) = ClientSession::start(ClientConfig::new("f"), addr("10.0.0.1:69"));
    let tid = addr("10.0.0.1:2000");
    let _ = c.handle(ClientEvent::Packet {
        from: tid,
        packet: Packet::Data {
            block: 1,
            data: b"abc".to_vec(),
        },
    });
    c
}

/// After the final block a damaged datagram does not turn a complete transfer into a failure.
#[test]
fn a_malformed_datagram_while_dallying_still_completes() {
    let mut c = client_in_dally();
    let acts = c.handle(ClientEvent::Malformed {
        from: addr("10.0.0.1:2000"),
        error: tftpkit::DecodeError::Truncated,
        was_error: false,
    });
    assert!(!acts.iter().any(|a| matches!(a, ClientAction::Send { .. })));
    assert!(
        acts.iter()
            .any(|a| matches!(a, ClientAction::Finish(Outcome::Completed)))
    );
}

/// A peer that keeps retransmitting the final block cannot hold the session open for ever and
/// each re-ACK re-arms nothing.
#[test]
fn dally_ends_after_max_retries_reacknowledgements() {
    let mut c = client_in_dally();
    let mut finished = false;
    for i in 0..100 {
        let acts = c.handle(ClientEvent::Packet {
            from: addr("10.0.0.1:2000"),
            packet: Packet::Data {
                block: 1,
                data: b"abc".to_vec(),
            },
        });
        assert!(
            !acts.iter().any(|a| matches!(a, ClientAction::SetTimer(_))),
            "round {i}: {acts:?}"
        );
        if acts
            .iter()
            .any(|a| matches!(a, ClientAction::Finish(Outcome::Completed)))
        {
            finished = true;
            break;
        }
    }
    assert!(finished && c.is_done());
}

/// A window of 32768 blocks or more cannot be told apart from a stale ACK, so it is never
/// granted: the answer is 32767 at most, for the server and for what a client asks for.
#[test]
fn windows_are_capped_below_half_the_block_space() {
    let mut cfg = ServerConfig::default();
    cfg.max_windowsize = 65_535;
    cfg.max_window_bytes = 1 << 30;
    cfg.max_blksize = 8;
    let (mut s, _) = ServerSession::start(
        cfg,
        addr("10.0.0.2:4000"),
        rrq(&[("blksize", "8"), ("windowsize", "65535")]),
    );
    let acts = s.handle(ServerEvent::FileOpened { size: 1 << 20 });
    let oack = acts
        .iter()
        .find_map(|a| match a {
            ServerAction::Send {
                packet: Packet::Oack(o),
                ..
            } => Some(o.clone()),
            _ => None,
        })
        .expect("an OACK");
    assert_eq!(oack.get("windowsize"), Some("32767"));
    assert_eq!(sends(&acts), 1);

    let mut client_cfg = ClientConfig::new("f");
    client_cfg.windowsize = Some(65_535);
    let (_c, acts) = ClientSession::start(client_cfg, addr("10.0.0.1:69"));
    let rrq = acts
        .iter()
        .find_map(|a| match a {
            ClientAction::Send {
                packet: Packet::Rrq(r),
                ..
            } => Some(r.clone()),
            _ => None,
        })
        .expect("an RRQ");
    assert_eq!(rrq.options.get("windowsize"), Some("32767"));
}
