//! An OACK is only acceptable as the first reply. Found by mutation: the `AwaitFirst`
//! transition on a first DATA and the `next == 1` guard of the retransmitted-OACK path were
//! both untested, so a late OACK could renegotiate a running transfer.
use std::net::SocketAddr;

use tftpkit::{ClientAction, ClientConfig, ClientEvent, ClientSession, Options, Packet};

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

fn oack(opts: &[(&str, &str)]) -> Packet {
    let mut o = Options::new();
    for (n, v) in opts {
        o.push(n, *v);
    }
    Packet::Oack(o)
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
fn an_oack_after_the_first_data_block_is_ignored() {
    let mut c = start(|c| c.blksize = Some(1024));
    // the server ignored the option and just sends DATA 1 of 512 bytes
    let acts = c.handle(from_tid(data(1, &[7; 512])));
    assert_eq!(sent(&acts), [&Packet::Ack { block: 1 }]);
    let acts = c.handle(from_tid(oack(&[("blksize", "1024")])));
    assert!(acts.is_empty(), "late OACK must be ignored, got {acts:?}");
    assert_eq!(c.blksize(), 512, "block size must not change mid-transfer");
}

#[test]
fn a_repeated_oack_is_only_re_acked_before_any_data() {
    let mut c = start(|c| c.blksize = Some(1024));
    c.handle(from_tid(oack(&[("blksize", "1024")])));
    // before DATA 1: our ACK 0 may have been lost, so the OACK is answered again
    let acts = c.handle(from_tid(oack(&[("blksize", "1024")])));
    assert_eq!(sent(&acts), [&Packet::Ack { block: 0 }]);
    // after DATA 1 it is not
    c.handle(from_tid(data(1, &[7; 1024])));
    let acts = c.handle(from_tid(oack(&[("blksize", "1024")])));
    assert!(acts.is_empty(), "got {acts:?}");
}
