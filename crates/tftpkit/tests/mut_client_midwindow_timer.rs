//! Every accepted block restarts the retransmission timer, also in the middle of a window
//! where no ACK is sent. Found by mutation: the `SetTimer` in that branch was never checked,
//! so a window-size 8 receiver could be left with a stale timer and time out mid-window.
use std::net::SocketAddr;
use std::time::Duration;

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
fn a_block_in_the_middle_of_a_window_restarts_the_timer() {
    let mut c = start(|c| {
        c.windowsize = Some(2);
        c.timeout = Duration::from_secs(3);
    });
    let acts = c.handle(from_tid(oack(&[("windowsize", "2")])));
    assert_eq!(sent(&acts), [&Packet::Ack { block: 0 }]);
    let acts = c.handle(from_tid(data(1, &[1; 512])));
    assert!(sent(&acts).is_empty(), "no ACK mid-window");
    assert!(
        acts.contains(&ClientAction::SetTimer(Duration::from_secs(3))),
        "the timer is re-armed, got {acts:?}"
    );
}
