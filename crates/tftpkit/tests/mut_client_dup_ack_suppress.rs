//! A sequence error is answered with one ACK per burst; the suppression is cleared again by a
//! retransmission timeout and by an accepted in-order block. Found by mutation: removing either
//! reset changed nothing observable to the suite, but left the client mute after the next
//! genuine gap, so a sender whose window was lost would never be told where to resume.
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

fn at_block_one() -> ClientSession {
    let mut c = start(|_| {});
    let acts = c.handle(from_tid(data(1, &[1; 512])));
    assert_eq!(sent(&acts), [&Packet::Ack { block: 1 }]);
    c
}

#[test]
fn a_timeout_re_arms_the_duplicate_ack() {
    let mut c = at_block_one();
    let acts = c.handle(from_tid(data(3, &[3; 512]))); // block 2 was lost
    assert_eq!(sent(&acts), [&Packet::Ack { block: 1 }]);
    let acts = c.handle(from_tid(data(4, &[4; 512])));
    assert!(sent(&acts).is_empty(), "one ACK per burst");
    let acts = c.handle(ClientEvent::Timeout); // nothing more arrived: resend
    assert_eq!(sent(&acts), [&Packet::Ack { block: 1 }]);
    let acts = c.handle(from_tid(data(3, &[3; 512]))); // the sender restarts its window
    assert_eq!(
        sent(&acts),
        [&Packet::Ack { block: 1 }],
        "a new burst gets a new ACK"
    );
}

#[test]
fn an_accepted_block_re_arms_the_duplicate_ack() {
    let mut c = at_block_one();
    c.handle(from_tid(data(3, &[3; 512]))); // gap: ACK 1, now suppressed
    let acts = c.handle(from_tid(data(2, &[2; 512]))); // block 2 arrives after all
    assert_eq!(sent(&acts), [&Packet::Ack { block: 2 }]);
    let acts = c.handle(from_tid(data(5, &[5; 512]))); // a different gap (3 and 4 missing)
    assert_eq!(
        sent(&acts),
        [&Packet::Ack { block: 2 }],
        "progress ended the earlier burst"
    );
}
