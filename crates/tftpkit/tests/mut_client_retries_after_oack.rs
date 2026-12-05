//! A good OACK resets the retry count (found by the mutation sweep: `client.rs` `retries = 0`).

mod common;

use common::addr;
use tftpkit::{ClientAction, ClientConfig, ClientEvent, ClientSession, Options, Outcome, Packet};

#[test]
fn a_good_oack_gives_a_fresh_retry_budget() {
    let mut cfg = ClientConfig::new("f");
    cfg.blksize = Some(512);
    cfg.max_retries = 2;
    let (mut c, _) = ClientSession::start(cfg, addr("10.0.0.1:69"));
    // one timeout spends one retry on the RRQ
    let acts = c.handle(ClientEvent::Timeout);
    assert!(acts.iter().any(|a| matches!(a, ClientAction::Send { .. })));
    let mut o = Options::new();
    o.push("blksize", "512");
    let acts = c.handle(ClientEvent::Packet {
        from: addr("10.0.0.1:2000"),
        packet: Packet::Oack(o),
    });
    assert!(acts.iter().any(|a| matches!(
        a,
        ClientAction::Send {
            packet: Packet::Ack { block: 0 },
            ..
        }
    )));
    // with the budget reset, exactly two more timeouts resend ACK 0 and the third gives up
    for _ in 0..2 {
        let acts = c.handle(ClientEvent::Timeout);
        assert!(acts.iter().any(|a| matches!(
            a,
            ClientAction::Send {
                packet: Packet::Ack { block: 0 },
                ..
            }
        )));
    }
    let acts = c.handle(ClientEvent::Timeout);
    assert!(
        acts.iter()
            .any(|a| matches!(a, ClientAction::Finish(Outcome::TimedOut)))
    );
}
