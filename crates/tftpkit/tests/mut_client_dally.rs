//! While dallying after the last block the client ends quietly on an ERROR and ignores
//! stray request/ACK packets. Found by mutation: neither branch was exercised.
use std::net::SocketAddr;

use tftpkit::{ClientAction, ClientConfig, ClientEvent, ClientSession, ErrorCode, Outcome, Packet};

const SERVER: &str = "10.0.0.1:69";
const TID: &str = "10.0.0.1:50000";

fn addr(s: &str) -> SocketAddr {
    s.parse().unwrap()
}

fn from_tid(packet: Packet) -> ClientEvent {
    ClientEvent::Packet {
        from: addr(TID),
        packet,
    }
}

fn data(block: u16, bytes: &[u8]) -> Packet {
    Packet::Data {
        block,
        data: bytes.to_vec(),
    }
}

fn sent(acts: &[ClientAction]) -> Vec<&Packet> {
    acts.iter()
        .filter_map(|a| match a {
            ClientAction::Send { packet, .. } => Some(packet),
            _ => None,
        })
        .collect()
}

fn start(f: impl FnOnce(&mut ClientConfig)) -> ClientSession {
    let mut cfg = ClientConfig::new("f");
    f(&mut cfg);
    ClientSession::start(cfg, addr(SERVER)).0
}

fn dallying() -> ClientSession {
    let mut c = start(|_| {});
    let acts = c.handle(from_tid(data(1, b"abc")));
    assert_eq!(sent(&acts), [&Packet::Ack { block: 1 }]);
    c
}

#[test]
fn an_error_while_dallying_still_counts_as_completed() {
    let mut c = dallying();
    let acts = c.handle(from_tid(Packet::error(ErrorCode::NotDefined, "bye")));
    assert!(
        matches!(acts.as_slice(), [ClientAction::Finish(Outcome::Completed)]),
        "got {acts:?}"
    );
}

#[test]
fn an_ack_while_dallying_is_ignored_not_answered_with_an_error() {
    let mut c = dallying();
    let acts = c.handle(from_tid(Packet::Ack { block: 1 }));
    assert!(acts.is_empty(), "got {acts:?}");
    assert!(!c.is_done());
    // and the session still ends normally on its dally timeout
    let acts = c.handle(ClientEvent::Timeout);
    assert!(matches!(
        acts.as_slice(),
        [ClientAction::Finish(Outcome::Completed)]
    ));
}
