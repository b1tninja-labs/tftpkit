//! Evidence tests for ROADMAP rows `tftp.hostile.fuzz` (server read path, bounded allocation)
//! and `tftp.timer` (a stray `Timeout` spends a retry). Each test names its row.
#![allow(
    clippy::cast_possible_truncation,
    clippy::too_many_lines,
    clippy::assert_is_empty,
    clippy::field_reassign_with_default
)]

mod common;

use common::{SplitMix64, addr, fuzz_iterations};
use tftpkit::{
    Mode, Options, Outcome, Packet, Request, ServerAction, ServerConfig, ServerEvent, ServerSession,
};

fn rrq(opts: &[(&str, &str)]) -> Packet {
    let mut options = Options::new();
    for (n, v) in opts {
        options.push(n, *v);
    }
    Packet::Rrq(Request {
        filename: "boot/x".into(),
        mode: Mode::Octet,
        options,
    })
}

fn data_blocks(acts: &[ServerAction]) -> Vec<(u16, Vec<u8>)> {
    acts.iter()
        .filter_map(|a| match a {
            ServerAction::Send {
                packet: Packet::Data { block, data },
                ..
            } => Some((*block, data.clone())),
            _ => None,
        })
        .collect()
}

fn read_of(acts: &[ServerAction]) -> Option<(u64, usize)> {
    acts.iter().find_map(|a| match a {
        ServerAction::Read { offset, len } => Some((*offset, *len)),
        _ => None,
    })
}

fn finished(acts: &[ServerAction]) -> Option<&Outcome> {
    acts.iter().find_map(|a| match a {
        ServerAction::Finish(o) => Some(o),
        _ => None,
    })
}

/// `tftp.hostile.fuzz`: the server's read path under random option sets, correct and wrong
/// length reads, in-window and out-of-window ACKs and timeouts. Never panics; every DATA block
/// carries exactly the file bytes it claims; a wrong-length read ends the session `Failed`;
/// no `Read` exceeds `max_window_bytes`; nothing is emitted after `Finish`.
#[test]
fn server_read_path_survives_random_reads_acks_and_timeouts() {
    let peer = addr("10.0.0.2:4000");
    let mut rng = SplitMix64(0x5EAD_9A7B);
    let mut served_blocks = 0u64;
    let mut wrong_len = 0u64;
    for round in 0..fuzz_iterations(1500) {
        let size = rng.below(4000);
        let file = rng.bytes(size as usize);
        let mut opts: Vec<(&str, String)> = Vec::new();
        if rng.below(3) != 0 {
            opts.push(("blksize", (8 + rng.below(1600)).to_string()));
        }
        if rng.below(3) != 0 {
            opts.push(("windowsize", (1 + rng.below(12)).to_string()));
        }
        let o: Vec<(&str, &str)> = opts.iter().map(|(n, v)| (*n, v.as_str())).collect();
        let mut cfg = ServerConfig::default();
        cfg.max_window_bytes = 600 + rng.below(8000) as usize;
        cfg.max_blksize = 600;
        cfg.max_retries = 1 + rng.below(4) as u32;
        let max_window_bytes = cfg.max_window_bytes;
        let (mut s, acts) = ServerSession::start(cfg, peer, rrq(&o));
        assert!(finished(&acts).is_none(), "round {round}");
        let mut acts = s.handle(ServerEvent::FileOpened { size });
        let mut pending: Option<(u64, usize)> = None;
        let mut sent: Vec<u16> = Vec::new();
        for step in 0..120 {
            if let Some((offset, len)) = read_of(&acts) {
                assert!(
                    len <= max_window_bytes,
                    "round {round} step {step}: read {len}"
                );
                pending = Some((offset, len));
            }
            let blk = s.negotiated().map_or(512, |n| usize::from(n.blksize));
            for (b, d) in data_blocks(&acts) {
                let start = ((usize::from(b) - 1) * blk).min(file.len());
                let end = (start + blk).min(file.len());
                assert_eq!(d, file[start..end], "round {round} block {b}");
                served_blocks += 1;
                sent.push(b);
            }
            if finished(&acts).is_some() {
                assert!(s.is_done());
                assert!(s.handle(ServerEvent::Timeout).is_empty());
                assert!(
                    s.handle(ServerEvent::ReadDone(vec![0; 3])).is_empty(),
                    "round {round}"
                );
                break;
            }
            let mut expect_fail = false;
            let ev = match (pending, rng.below(10)) {
                (Some((offset, len)), 0..=5) => {
                    pending = None;
                    let o = offset as usize;
                    ServerEvent::ReadDone(file[o..o + len].to_vec())
                }
                (Some((_, len)), 6) => {
                    pending = None;
                    let n = [0, len + 1, len.saturating_sub(1), len + 700][rng.below(4) as usize];
                    let n = if n == len { len + 1 } else { n };
                    expect_fail = true;
                    wrong_len += 1;
                    ServerEvent::ReadDone(rng.bytes(n))
                }
                (_, 7) => ServerEvent::Timeout,
                (None, 8) => {
                    let n = rng.below(50) as usize;
                    ServerEvent::ReadDone(rng.bytes(n))
                }
                _ => {
                    let pick = match rng.below(5) {
                        0 => 0,
                        1 => sent.last().copied().unwrap_or(1),
                        2 => sent.first().copied().unwrap_or(1),
                        3 => sent.last().copied().unwrap_or(0).wrapping_add(1),
                        _ => rng.next_u64() as u16,
                    };
                    ServerEvent::Packet {
                        from: peer,
                        packet: Packet::Ack { block: pick },
                    }
                }
            };
            acts = s.handle(ev);
            if expect_fail {
                assert!(
                    matches!(finished(&acts), Some(Outcome::Failed(_))),
                    "round {round}: wrong-length read must fail the session, got {acts:?}"
                );
            }
        }
    }
    assert!(
        served_blocks > 1000,
        "the run must reach the read path: {served_blocks}"
    );
    assert!(wrong_len > 50, "wrong-length reads were exercised");
}

/// `tftp.hostile.fuzz` clause "no allocation sized from an unchecked field": option values
/// that claim the largest legal sizes allocate nothing before the file is opened (the session's
/// whole state stays under a stated bound, measured by its `Debug` text since a counting
/// allocator needs `unsafe`, which the lint table forbids), and the `Read` that follows is
/// never larger than `max_window_bytes`, however large `blksize`, `windowsize` and `tsize` claim.
#[test]
fn huge_option_values_allocate_nothing_before_open_and_bound_the_read() {
    const PRE_OPEN_STATE_BOUND: usize = 4096;
    let peer = addr("10.0.0.2:4000");
    for max_window_bytes in [1000usize, 65_464, 100_000, 1 << 20] {
        let mut cfg = ServerConfig::default();
        cfg.max_blksize = 65_464;
        cfg.max_windowsize = 65_535;
        cfg.max_window_bytes = max_window_bytes;
        cfg.max_file_size = u64::MAX;
        for blk in ["65464", "1456", "8", "99999999999999999999"] {
            let wire = rrq(&[
                ("blksize", blk),
                ("windowsize", "65535"),
                ("tsize", "18446744073709551615"),
                ("timeout", "255"),
            ])
            .encode()
            .unwrap();
            let pkt = Packet::decode(&wire).unwrap();
            let (mut s, acts) = ServerSession::start(cfg.clone(), peer, pkt);
            assert_eq!(acts.len(), 1, "only the Open action: {acts:?}");
            assert!(matches!(acts[0], ServerAction::Open { .. }));
            assert!(
                format!("{s:?}").len() < PRE_OPEN_STATE_BOUND,
                "state before open must stay small"
            );
            let acts = s.handle(ServerEvent::FileOpened { size: 1 << 40 });
            assert!(read_of(&acts).is_none(), "OACK first: {acts:?}");
            let acts = s.handle(ServerEvent::Packet {
                from: peer,
                packet: Packet::Ack { block: 0 },
            });
            let (_, len) = read_of(&acts).expect("a Read after ACK 0");
            assert!(
                len <= max_window_bytes,
                "blksize {blk}, cap {max_window_bytes}: Read of {len} bytes"
            );
            assert!(
                format!("{s:?}").len() < PRE_OPEN_STATE_BOUND,
                "no window buffer exists until the data arrives"
            );
        }
    }
}

/// `tftp.timer`: a `Timeout` nobody meant (a stale firing) is indistinguishable from a due one.
/// It resends the whole window and spends a retry, and `max_retries` of them in a row end the
/// session `TimedOut` although the client never stopped being reachable.
#[test]
fn stray_timeouts_resend_the_window_and_spend_retries_until_timed_out() {
    let peer = addr("10.0.0.2:4000");
    let mut cfg = ServerConfig::default();
    cfg.max_retries = 3;
    let (mut s, _) = ServerSession::start(cfg, peer, rrq(&[("windowsize", "3"), ("blksize", "8")]));
    let acts = s.handle(ServerEvent::FileOpened { size: 100 });
    assert!(matches!(
        acts[0],
        ServerAction::Send {
            packet: Packet::Oack(_),
            ..
        }
    ));
    let acts = s.handle(ServerEvent::Packet {
        from: peer,
        packet: Packet::Ack { block: 0 },
    });
    assert_eq!(read_of(&acts), Some((0, 24)));
    let file: Vec<u8> = (0..100u8).collect();
    let first = s.handle(ServerEvent::ReadDone(file[..24].to_vec()));
    let window = data_blocks(&first);
    assert_eq!(window.len(), 3);

    for n in 1..=3 {
        let acts = s.handle(ServerEvent::Timeout);
        assert_eq!(
            data_blocks(&acts),
            window,
            "stray timeout {n} resends the window"
        );
        assert!(acts.iter().any(|a| matches!(a, ServerAction::SetTimer(_))));
        assert!(finished(&acts).is_none(), "retry {n} of 3 is still allowed");
    }
    let acts = s.handle(ServerEvent::Timeout);
    assert_eq!(finished(&acts), Some(&Outcome::TimedOut), "{acts:?}");
    assert!(data_blocks(&acts).is_empty());
    assert!(s.is_done());
}
