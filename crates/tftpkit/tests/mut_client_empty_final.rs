//! A file that is an exact multiple of the block size ends with an empty block; no empty
//! `Deliver` is produced for it. Found by mutation (`!data.is_empty()` replaced by `true`).
use std::net::SocketAddr;

use tftpkit::{ClientAction, ClientConfig, ClientEvent, ClientSession, Packet};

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

#[test]
fn the_empty_terminating_block_delivers_nothing() {
    let mut c = start(|_| {});
    let acts = c.handle(from_tid(data(1, &[1; 512])));
    assert!(
        acts.iter()
            .any(|a| matches!(a, ClientAction::Deliver { offset: 0, .. }))
    );
    let acts = c.handle(from_tid(data(2, &[])));
    assert!(
        !acts
            .iter()
            .any(|a| matches!(a, ClientAction::Deliver { .. })),
        "no zero-length Deliver, got {acts:?}"
    );
    assert_eq!(
        sent(&acts),
        [&Packet::Ack { block: 2 }],
        "but the final block is acknowledged"
    );
}
