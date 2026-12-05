//! Evidence tests for ROADMAP rows that the copied suites did not prove directly.
//!
//! Rows: `tftp.modes`, `tftp.netascii`, `tftp.wrq-refused`, `tftp.limits.memory`,
//! `tftp.hostile.amplify`. Each test names its row in its doc comment.
#![allow(
    clippy::cast_possible_truncation,
    clippy::too_many_lines,
    clippy::assert_is_empty
)]

mod common;

use common::addr;
use std::net::SocketAddr;
use tftpkit::{
    ClientAction, ClientConfig, ClientEvent, ClientSession, DecodeError, ErrorCode, FileProvider,
    FileReader, MemoryFiles, Mode, Options, Outcome, Packet, Request, ServerAction, ServerConfig,
    ServerEvent, ServerSession,
};

fn rrq(name: &str, mode: Mode, opts: &[(&str, &str)]) -> Packet {
    let mut options = Options::new();
    for (n, v) in opts {
        options.push(n, *v);
    }
    Packet::Rrq(Request {
        filename: name.into(),
        mode,
        options,
    })
}

fn sends(acts: &[ServerAction]) -> Vec<&Packet> {
    acts.iter()
        .filter_map(|a| match a {
            ServerAction::Send { packet, .. } => Some(packet),
            _ => None,
        })
        .collect()
}

fn opens(acts: &[ServerAction]) -> usize {
    acts.iter()
        .filter(|a| matches!(a, ServerAction::Open { .. }))
        .count()
}

fn is_error(p: &Packet, code: ErrorCode) -> bool {
    matches!(p, Packet::Error { code: c, .. } if *c == code)
}

const PEER: &str = "10.0.0.2:40000";

/// `tftp.modes`: the mode string is matched case-insensitively all the way through the session:
/// `OcTeT` is served (an `Open` is requested), `NetAscii` and `MAIL` are refused with 4.
#[test]
fn modes_are_matched_case_insensitively_and_only_octet_is_served() {
    let peer = addr(PEER);
    for (wire, served) in [
        (&b"\x00\x01f\x00OcTeT\x00"[..], true),
        (&b"\x00\x01f\x00OCTET\x00"[..], true),
        (&b"\x00\x01f\x00NetAscii\x00"[..], false),
        (&b"\x00\x01f\x00MAIL\x00"[..], false),
    ] {
        let first = Packet::decode(wire).unwrap();
        let (s, acts) = ServerSession::start(ServerConfig::default(), peer, first);
        if served {
            assert_eq!(opens(&acts), 1, "{wire:?}");
            assert!(!s.is_done());
        } else {
            let out = sends(&acts);
            assert_eq!(out.len(), 1, "{wire:?}");
            assert!(is_error(out[0], ErrorCode::IllegalOperation), "{wire:?}");
            assert!(s.is_done());
        }
    }
}

/// `tftp.netascii` (D1): a netascii or mail request never opens a file; the only action
/// sequence is one ERROR 4 then `Finish(Refused)`, and later events are inert.
#[test]
fn netascii_and_mail_never_open_a_file() {
    let peer = addr(PEER);
    for m in [Mode::Netascii, Mode::Mail] {
        let (mut s, acts) = ServerSession::start(
            ServerConfig::default(),
            peer,
            rrq("f", m, &[("blksize", "512")]),
        );
        assert_eq!(opens(&acts), 0, "{m:?} reached the provider");
        assert_eq!(acts.len(), 2, "{acts:?}");
        assert!(matches!(
            &acts[0],
            ServerAction::Send { to, packet } if *to == peer && is_error(packet, ErrorCode::IllegalOperation)
        ));
        assert!(matches!(
            &acts[1],
            ServerAction::Finish(Outcome::Refused(_))
        ));
        assert!(s.is_done());
        // a late FileOpened (a caller that opened anyway) produces nothing
        assert!(s.handle(ServerEvent::FileOpened { size: 10 }).is_empty());
    }
}

/// `tftp.wrq-refused`: a WRQ (any mode, with options) is refused with ERROR 2 as the first and
/// only packet, no `Open` is requested, and the session is finished: there is no write state.
#[test]
fn wrq_is_refused_with_access_violation_and_never_opens() {
    let peer = addr(PEER);
    for m in [Mode::Octet, Mode::Netascii, Mode::Mail] {
        let wrq = Packet::Wrq(Request {
            filename: "up".into(),
            mode: m,
            options: {
                let mut o = Options::new();
                o.push("tsize", "100");
                o
            },
        });
        let (mut s, acts) = ServerSession::start(ServerConfig::default(), peer, wrq);
        assert_eq!(opens(&acts), 0);
        assert_eq!(acts.len(), 2, "{acts:?}");
        assert!(matches!(
            &acts[0],
            ServerAction::Send { to, packet } if *to == peer && is_error(packet, ErrorCode::AccessViolation)
        ));
        assert!(matches!(
            &acts[1],
            ServerAction::Finish(Outcome::Refused(_))
        ));
        assert!(s.is_done());
        // DATA from the uploader is not accepted either
        assert!(
            s.handle(ServerEvent::Packet {
                from: peer,
                packet: Packet::Data {
                    block: 1,
                    data: vec![0; 512]
                }
            })
            .is_empty()
        );
    }
}

/// Drive a session against `files`, answering `Open` and `Read`, acknowledging every DATA window, and return
/// (largest Read len, largest DATA payload, most DATA packets in one burst, completed).
fn run_to_end(
    cfg: ServerConfig,
    files: &MemoryFiles,
    opts: &[(&str, &str)],
    name: &str,
) -> (usize, usize, usize, bool) {
    let peer = addr(PEER);
    let (mut s, mut acts) = ServerSession::start(cfg, peer, rrq(name, Mode::Octet, opts));
    let mut reader: Option<Box<dyn FileReader>> = None;
    let (mut max_read, mut max_payload, mut max_burst) = (0usize, 0usize, 0usize);
    let mut done = false;
    for _ in 0..100_000 {
        let mut next = Vec::new();
        let mut burst: Vec<u16> = Vec::new();
        for a in acts.drain(..) {
            match a {
                ServerAction::Open { name } => {
                    next.extend(s.handle(match files.open(&name) {
                        Ok(r) => {
                            let size = r.size();
                            reader = Some(r);
                            ServerEvent::FileOpened { size }
                        }
                        Err(e) => ServerEvent::FileFailed(e),
                    }));
                }
                ServerAction::Read { offset, len } => {
                    max_read = max_read.max(len);
                    let d = reader.as_mut().unwrap().read_at(offset, len).unwrap();
                    next.extend(s.handle(ServerEvent::ReadDone(d)));
                }
                ServerAction::Send {
                    packet: Packet::Data { block, data },
                    ..
                } => {
                    max_payload = max_payload.max(data.len());
                    burst.push(block);
                }
                ServerAction::Send {
                    packet: Packet::Oack(_),
                    ..
                } => next.extend(s.handle(ServerEvent::Packet {
                    from: peer,
                    packet: Packet::Ack { block: 0 },
                })),
                ServerAction::Finish(Outcome::Completed) => done = true,
                _ => {}
            }
        }
        max_burst = max_burst.max(burst.len());
        if let Some(last) = burst.last() {
            next.extend(s.handle(ServerEvent::Packet {
                from: peer,
                packet: Packet::Ack { block: *last },
            }));
        }
        if next.is_empty() {
            break;
        }
        acts = next;
    }
    (max_read, max_payload, max_burst, done)
}

/// `tftp.limits.memory`: for a client asking for the largest possible window (`windowsize`
/// 65535, `blksize` 65464) against a tight config, no `Read` asks for more than
/// `max_window_bytes`, no DATA payload exceeds the granted `blksize`, no burst exceeds the
/// granted window, and the transfer still completes. Also checks `max_file_size` and
/// `max_name_len` refuse before any read / open.
#[test]
fn limits_bound_per_transfer_memory_for_the_largest_window() {
    let mut files = MemoryFiles::new();
    files.insert("big", (0..200_000u32).map(|i| (i % 253) as u8).collect());

    let cfg = ServerConfig {
        max_blksize: 1456,
        max_windowsize: 1000,
        max_window_bytes: 10_000,
        ..ServerConfig::default()
    };
    let (max_read, max_payload, max_burst, done) = run_to_end(
        cfg.clone(),
        &files,
        &[("blksize", "65464"), ("windowsize", "65535")],
        "big",
    );
    assert!(done);
    assert!(max_read <= cfg.max_window_bytes, "read {max_read}");
    assert!(max_payload <= 1456, "payload {max_payload}");
    assert_eq!(max_burst, 6, "10_000 / 1456 blocks per window");
    assert!(max_burst * max_payload <= cfg.max_window_bytes);

    // defaults: the largest window the default config can grant fits its own byte budget
    let d = ServerConfig::default();
    let (max_read, _, burst, done) = run_to_end(
        d.clone(),
        &files,
        &[("blksize", "65464"), ("windowsize", "65535")],
        "big",
    );
    assert!(done);
    assert_eq!(burst, usize::from(d.max_windowsize));
    assert!(max_read <= d.max_window_bytes);

    // max_file_size: refused with 3 before any Read
    let small = ServerConfig {
        max_file_size: 1000,
        ..ServerConfig::default()
    };
    let (mut s, acts) = ServerSession::start(small, addr(PEER), rrq("big", Mode::Octet, &[]));
    assert_eq!(opens(&acts), 1);
    let acts = s.handle(ServerEvent::FileOpened { size: 200_000 });
    assert!(
        !acts.iter().any(|a| matches!(a, ServerAction::Read { .. })),
        "{acts:?}"
    );
    assert!(is_error(sends(&acts)[0], ErrorCode::DiskFull));

    // max_name_len: exactly the limit is opened, one more is refused with no Open
    let n = ServerConfig {
        max_name_len: 16,
        ..ServerConfig::default()
    };
    let (_, a) = ServerSession::start(
        n.clone(),
        addr(PEER),
        rrq(&"a".repeat(16), Mode::Octet, &[]),
    );
    assert_eq!(opens(&a), 1);
    let (s, a) = ServerSession::start(n, addr(PEER), rrq(&"a".repeat(17), Mode::Octet, &[]));
    assert_eq!(opens(&a), 0);
    assert!(s.is_done());
}

// ---- tftp.hostile.amplify ------------------------------------------------------------------
//
// "Stated multiple", chosen here from what the code does: an ERROR reply is
// 4 + len(message) + 1 octets, and the server's messages are at most ~40 octets, so the reply
// to a *request* (RRQ/WRQ, at least 9 octets on the wire: opcode, name, mode) is at most
// `AMPLIFY_FACTOR` (8) times the request length, and a reply to any datagram is one packet.

const AMPLIFY_FACTOR: usize = 8;

fn reply_len(p: &Packet) -> usize {
    p.encode().unwrap().len()
}

/// `tftp.hostile.amplify`: every refused request (bad mode, WRQ, bad name, wrong packet type,
/// too-big file) gets exactly one packet, which is an ERROR no more than 8x the request size.
#[test]
fn refused_requests_get_one_small_error_packet() {
    let peer = addr(PEER);
    let long_name = format!("{}/x", "a".repeat(300));
    let cases: Vec<Packet> = vec![
        rrq("f", Mode::Netascii, &[]),
        rrq("f", Mode::Mail, &[]),
        rrq("../x", Mode::Octet, &[]),
        rrq("", Mode::Octet, &[]),
        rrq("con", Mode::Octet, &[]),
        rrq(
            &long_name,
            Mode::Octet,
            &[("blksize", "8"), ("windowsize", "9")],
        ),
        Packet::Wrq(Request {
            filename: "f".into(),
            mode: Mode::Octet,
            options: Options::new(),
        }),
        Packet::Ack { block: 1 },
        Packet::Data {
            block: 1,
            data: vec![],
        },
        Packet::Oack(Options::new()),
    ];
    for first in cases {
        let req_len = first.encode().unwrap().len();
        let (_, acts) = ServerSession::start(ServerConfig::default(), peer, first.clone());
        let out = sends(&acts);
        assert_eq!(out.len(), 1, "{first:?} -> {acts:?}");
        assert!(matches!(out[0], Packet::Error { .. }), "{first:?}");
        if matches!(first, Packet::Rrq(_) | Packet::Wrq(_)) {
            assert!(
                reply_len(out[0]) <= AMPLIFY_FACTOR * req_len,
                "{first:?}: {} octets for a {req_len}-octet request",
                reply_len(out[0])
            );
        }
    }
    // an over-limit file: refused after Open with one packet
    let cfg = ServerConfig {
        max_file_size: 1,
        ..ServerConfig::default()
    };
    let (mut s, _) = ServerSession::start(cfg, peer, rrq("f", Mode::Octet, &[]));
    let acts = s.handle(ServerEvent::FileOpened { size: 2 });
    assert_eq!(sends(&acts).len(), 1);
}

/// `tftp.hostile.amplify`: a datagram that fails to decode, from the peer or from a stranger,
/// is answered with at most one packet, and an `Open`/`Read` is never requested for it.
#[test]
fn malformed_datagrams_get_at_most_one_packet() {
    let peer = addr(PEER);
    let stranger: SocketAddr = addr("10.0.0.9:1");
    let errors = [
        DecodeError::Truncated,
        DecodeError::UnknownOpcode(9),
        DecodeError::UnknownMode,
        DecodeError::MissingTerminator,
        DecodeError::InvalidUtf8,
        DecodeError::EmptyOptionName,
        DecodeError::DuplicateOption("blksize".into()),
        DecodeError::RequestTooLong,
        DecodeError::BadAckLength,
    ];
    for from in [peer, stranger] {
        for e in &errors {
            let (mut s, _) =
                ServerSession::start(ServerConfig::default(), peer, rrq("f", Mode::Octet, &[]));
            let acts = s.handle(ServerEvent::Malformed {
                from,
                error: e.clone(),
            });
            assert_eq!(sends(&acts).len(), 1, "{from} {e:?} -> {acts:?}");
            assert_eq!(opens(&acts), 0);
        }
    }
    // the client side: a packet from a stranger before the lock is answered with at most one
    let (mut c, _) = ClientSession::start(ClientConfig::new("f"), addr("10.0.0.1:69"));
    let acts = c.handle(ClientEvent::Packet {
        from: addr("10.0.0.1:2000"),
        packet: Packet::Oack(Options::new()),
    });
    let n = acts
        .iter()
        .filter(|a| matches!(a, ClientAction::Send { .. }))
        .count();
    assert!(n <= 1, "{acts:?}");
}

/// `tftp.hostile.amplify`: the server never answers an ERROR with an ERROR, whoever sent it.
/// FAILS today: a stranger's ERROR is answered with ERROR 5 (`server.rs` `handle`, wrong-TID
/// branch does not look at the packet type).
#[test]
#[ignore = "tftp.hostile.amplify: ServerSession answers a stranger's ERROR with ERROR 5; ERROR must never be answered"]
fn server_never_answers_an_error_with_an_error() {
    let peer = addr(PEER);
    let stranger = addr("10.0.0.9:1");
    let (mut s, _) =
        ServerSession::start(ServerConfig::default(), peer, rrq("f", Mode::Octet, &[]));
    for code in [
        ErrorCode::NotDefined,
        ErrorCode::UnknownTid,
        ErrorCode::Other(99),
    ] {
        let acts = s.handle(ServerEvent::Packet {
            from: stranger,
            packet: Packet::error(code, "x"),
        });
        assert!(
            sends(&acts).is_empty(),
            "ERROR from a stranger was answered: {acts:?}"
        );
    }
    // from the peer, an ERROR ends the session silently
    let acts = s.handle(ServerEvent::Packet {
        from: peer,
        packet: Packet::error(ErrorCode::NotDefined, "x"),
    });
    assert!(sends(&acts).is_empty());
}

/// `tftp.hostile.amplify`: the client never answers an ERROR with an ERROR.
/// FAILS today: a stranger's ERROR after the lock gets ERROR 5 (`client.rs` `on_packet`).
#[test]
#[ignore = "tftp.hostile.amplify: ClientSession answers a stranger's ERROR with ERROR 5; ERROR must never be answered"]
fn client_never_answers_an_error_with_an_error() {
    let server = addr("10.0.0.1:69");
    let tid = addr("10.0.0.1:2000");
    let (mut c, _) = ClientSession::start(ClientConfig::new("f"), server);
    let _ = c.handle(ClientEvent::Packet {
        from: tid,
        packet: Packet::Data {
            block: 1,
            data: vec![0; 512],
        },
    });
    let acts = c.handle(ClientEvent::Packet {
        from: addr("10.0.0.1:3000"),
        packet: Packet::error(ErrorCode::NotDefined, "x"),
    });
    assert!(
        !acts.iter().any(|a| matches!(a, ClientAction::Send { .. })),
        "{acts:?}"
    );
}

/// `tftp.hostile.amplify`: a datagram that failed to decode is answered with an ERROR only if
/// it was not itself an ERROR (opcode 5). The session cannot tell: `Malformed` carries only the
/// `DecodeError`, so a truncated ERROR from the peer is answered with ERROR 4.
/// FAILS today.
#[test]
#[ignore = "tftp.hostile.amplify: a truncated ERROR packet decodes to Malformed and is answered with ERROR 4 (the event does not say it was an ERROR)"]
fn malformed_error_packet_is_not_answered() {
    let peer = addr(PEER);
    // opcode 5 with the error code cut short
    let wire: &[u8] = &[0, 5, 0];
    let err = Packet::decode(wire).unwrap_err();
    let (mut s, _) =
        ServerSession::start(ServerConfig::default(), peer, rrq("f", Mode::Octet, &[]));
    let acts = s.handle(ServerEvent::Malformed {
        from: peer,
        error: err,
    });
    assert!(sends(&acts).is_empty(), "{acts:?}");
}

/// `tftp.hostile.amplify`: reply size is at most 8x the datagram for *any* datagram of two or
/// more octets (a two-octet datagram can be a spoofed-source probe).
/// FAILS today: `to_error_packet` carries a 16-octet message, so 2-octet garbage earns a 21
/// octet ERROR (10.5x).
#[test]
#[ignore = "tftp.hostile.amplify: 2-octet malformed datagram is answered with a 21-octet ERROR (10.5x, over the chosen factor 8)"]
fn malformed_reply_is_at_most_8x_the_datagram() {
    for wire in [
        &b"\x00\x09"[..],
        b"\x00\x01",
        b"\x00\x03\x00",
        b"\xff\xff\xff",
    ] {
        let err = Packet::decode(wire).unwrap_err();
        let reply = err.to_error_packet();
        assert!(
            reply_len(&reply) <= AMPLIFY_FACTOR * wire.len(),
            "{wire:?}: {} octets for {} in",
            reply_len(&reply),
            wire.len()
        );
    }
}
