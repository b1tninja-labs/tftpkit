//! Session-state guards on the server side. Found by mutation: a DATA/OACK before the file is
//! open is a refusal (nothing started), not a failure, and a stray `FileOpened` after the open
//! must not be able to refuse or restart a running transfer.
use std::net::SocketAddr;

use tftpkit::{
    Mode, Options, Outcome, Packet, Request, ServerAction, ServerConfig, ServerEvent, ServerSession,
};

fn peer() -> SocketAddr {
    "10.0.0.2:40000".parse().unwrap()
}

fn rrq() -> Packet {
    Packet::Rrq(Request {
        filename: "f".into(),
        mode: Mode::Octet,
        options: Options::new(),
    })
}

fn finish(acts: &[ServerAction]) -> Option<&Outcome> {
    acts.iter().find_map(|a| match a {
        ServerAction::Finish(o) => Some(o),
        _ => None,
    })
}

#[test]
fn data_before_the_file_is_open_is_a_refusal_not_a_failure() {
    let (mut s, acts) = ServerSession::start(ServerConfig::default(), peer(), rrq());
    assert!(matches!(acts.as_slice(), [ServerAction::Open { .. }]));
    let acts = s.handle(ServerEvent::Packet {
        from: peer(),
        packet: Packet::Data {
            block: 1,
            data: vec![],
        },
    });
    assert!(
        matches!(finish(&acts), Some(Outcome::Refused(_))),
        "got {acts:?}"
    );
}

#[test]
fn data_after_the_transfer_started_is_a_failure() {
    let (mut s, _) = ServerSession::start(ServerConfig::default(), peer(), rrq());
    s.handle(ServerEvent::FileOpened { size: 3 });
    let acts = s.handle(ServerEvent::Packet {
        from: peer(),
        packet: Packet::Data {
            block: 1,
            data: vec![],
        },
    });
    assert!(
        matches!(finish(&acts), Some(Outcome::Failed(_))),
        "got {acts:?}"
    );
}

#[test]
fn a_second_file_opened_event_is_ignored() {
    let (mut s, _) = ServerSession::start(ServerConfig::default(), peer(), rrq());
    s.handle(ServerEvent::FileOpened { size: 3 });
    s.handle(ServerEvent::ReadDone(b"abc".to_vec()));
    // far above max_file_size: if it were looked at, it would refuse the running transfer
    let acts = s.handle(ServerEvent::FileOpened { size: 1 << 40 });
    assert!(acts.is_empty(), "got {acts:?}");
    assert!(!s.is_done());
}
