//! Server and client driven together over a seeded in-memory network.
#![allow(
    clippy::cast_possible_truncation,
    clippy::assert_is_empty,
    clippy::field_reassign_with_default,
    clippy::too_many_lines,
    clippy::unnecessary_wraps
)] // test code: seeded generators and fixtures cast and assign freely

mod common;

use common::{Scenario, SimResult, run};
use tftpkit::{ErrorCode, Outcome, Packet, Rollover};

fn check_ok(sc: &Scenario, r: &SimResult) {
    assert_eq!(
        r.client_outcome,
        Some(Outcome::Completed),
        "seed {}",
        sc.seed
    );
    assert!(r.received == sc.file, "payload differs, seed {}", sc.seed);
}

#[test]
fn plain_rfc1350_transfer_no_options() {
    for len in [0usize, 1, 511, 512, 513, 1024, 5000] {
        let sc = Scenario::new(1 + len as u64, len);
        let r = run(&sc);
        check_ok(&sc, &r);
        assert_eq!(r.negotiated, Some((512, 1)));
        assert_eq!(r.server_outcome, Some(Outcome::Completed));
        // RFC 2348: an exact multiple of the block size needs a final empty block.
        assert_eq!(r.data_sent, (len / 512 + 1) as u64, "len {len}");
    }
}

#[test]
fn options_blksize_windowsize_tsize() {
    let mut sc = Scenario::new(7, 100_000);
    sc.client.blksize = Some(1428);
    sc.client.windowsize = Some(16);
    sc.client.request_tsize = true;
    sc.client.timeout_secs = Some(2);
    let r = run(&sc);
    check_ok(&sc, &r);
    assert_eq!(r.announced_size, Some(100_000));
    // server caps: blksize 1456 (ok), windowsize 8
    assert_eq!(r.negotiated, Some((1428, 8)));
}

#[test]
fn unsupported_and_invalid_options_are_omitted() {
    let mut sc = Scenario::new(8, 3000);
    sc.client.blksize = Some(4); // below 8: omitted
    sc.client.windowsize = None;
    let r = run(&sc);
    check_ok(&sc, &r);
    assert_eq!(r.negotiated, Some((512, 1)));
}

#[test]
fn sweep_loss_dup_reorder() {
    let mut cases = 0;
    for (blk, win) in [
        (None, None),
        (Some(64u16), Some(1u16)),
        (Some(100), Some(4)),
        (Some(512), Some(8)),
    ] {
        for (loss, dup, jitter) in [
            (0, 0, 0),
            (10, 0, 0),
            (0, 30, 0),
            (0, 0, 20),
            (15, 20, 15),
            (25, 25, 30),
        ] {
            for seed in 0..6u64 {
                let mut sc = Scenario::new(
                    seed * 7919 + u64::from(loss) * 31 + 5,
                    20_000 + (seed as usize) * 333,
                );
                sc.client.blksize = blk;
                sc.client.windowsize = win;
                sc.loss = loss;
                sc.dup = dup;
                sc.jitter_ms = jitter;
                // retransmission timeout well above the jitter so reordering is not mistaken for loss
                sc.client.timeout = std::time::Duration::from_millis(200);
                sc.server.default_timeout = std::time::Duration::from_millis(200);
                let r = run(&sc);
                check_ok(&sc, &r);
                cases += 1;
            }
        }
    }
    assert_eq!(cases, 4 * 6 * 6);
}

/// Sorcerer's Apprentice: with every datagram duplicated and no loss the server must never
/// retransmit, so it sends each block exactly once.
#[test]
fn duplicated_acks_never_cause_retransmission() {
    for win in [1u16, 4] {
        let mut sc = Scenario::new(99, 64 * 200 + 17);
        sc.client.blksize = Some(64);
        sc.client.windowsize = Some(win);
        sc.dup = 100;
        // Reordering with windowsize > 1 legitimately restarts windows (RFC 7440 section 4).
        sc.jitter_ms = if win == 1 { 3 } else { 0 };
        let r = run(&sc);
        check_ok(&sc, &r);
        let blocks = (sc.file.len() / 64 + 1) as u64;
        assert_eq!(
            r.data_sent, blocks,
            "windowsize {win}: retransmission happened"
        );
    }
}

#[test]
fn block_numbers_wrap_after_65535() {
    // 8-byte blocks: 8 * 70000 bytes needs block numbers past 65535.
    let mut sc = Scenario::new(5, 8 * 70_000 + 3);
    sc.client.blksize = Some(8);
    sc.client.windowsize = Some(8);
    sc.server.max_blksize = 1456;
    let r = run(&sc);
    check_ok(&sc, &r);
    let wrapped = r
        .server_sent
        .iter()
        .any(|(_, _, p)| matches!(p, Packet::Data { block: 0, .. }));
    assert!(wrapped, "no DATA 0 seen");
}

#[test]
fn block_numbers_wrap_with_loss() {
    let mut sc = Scenario::new(6, 8 * 66_000 + 5);
    sc.client.blksize = Some(8);
    sc.client.windowsize = Some(4);
    sc.loss = 5;
    sc.dup = 5;
    sc.jitter_ms = 4;
    sc.client.timeout = std::time::Duration::from_millis(100);
    sc.server.default_timeout = std::time::Duration::from_millis(100);
    let r = run(&sc);
    check_ok(&sc, &r);
}

#[test]
fn rollover_refuse_server_side() {
    let mut sc = Scenario::new(5, 8 * 70_000);
    sc.client.blksize = Some(8);
    sc.server.rollover = Rollover::Refuse;
    let r = run(&sc);
    assert!(matches!(
        r.client_outcome,
        Some(Outcome::PeerError {
            code: ErrorCode::DiskFull,
            ..
        })
    ));
    assert!(matches!(r.server_outcome, Some(Outcome::Refused(_))));
    // a bigger block size makes it fit
    let mut sc = Scenario::new(5, 8 * 70_000);
    sc.client.blksize = Some(1024);
    sc.server.rollover = Rollover::Refuse;
    check_ok(&sc, &run(&sc));
}

#[test]
fn rollover_refuse_client_side() {
    let mut sc = Scenario::new(5, 8 * 70_000);
    sc.client.blksize = Some(8);
    sc.client.rollover = Rollover::Refuse;
    let r = run(&sc);
    assert!(matches!(r.client_outcome, Some(Outcome::Failed(_))));
    assert!(matches!(
        r.server_outcome,
        Some(Outcome::PeerError {
            code: ErrorCode::DiskFull,
            ..
        })
    ));
}

#[test]
fn file_not_found_and_bad_names() {
    for (name, code) in [
        ("nope.bin", ErrorCode::FileNotFound),
        ("../etc/passwd", ErrorCode::AccessViolation),
        ("/abs", ErrorCode::AccessViolation),
        ("a\\b", ErrorCode::AccessViolation),
        ("CON", ErrorCode::AccessViolation),
    ] {
        let mut sc = Scenario::new(3, 10);
        sc.client.filename = name.into();
        let r = run(&sc);
        assert!(
            matches!(&r.client_outcome, Some(Outcome::PeerError { code: c, .. }) if *c == code),
            "{name}: {:?}",
            r.client_outcome
        );
    }
}

#[test]
fn server_size_cap_refuses() {
    let mut sc = Scenario::new(3, 10_000);
    sc.server.max_file_size = 9_999;
    let r = run(&sc);
    assert!(matches!(
        r.client_outcome,
        Some(Outcome::PeerError {
            code: ErrorCode::DiskFull,
            ..
        })
    ));
}

#[test]
fn client_size_cap_aborts_on_tsize_and_on_data() {
    let mut sc = Scenario::new(3, 10_000);
    sc.client.request_tsize = true;
    sc.client.max_file_size = 5_000;
    let r = run(&sc);
    assert!(matches!(r.client_outcome, Some(Outcome::Failed(_))));
    assert!(matches!(
        r.server_outcome,
        Some(Outcome::PeerError {
            code: ErrorCode::DiskFull,
            ..
        })
    ));
    // no tsize: the cap trips on data instead
    let mut sc = Scenario::new(3, 10_000);
    sc.client.max_file_size = 5_000;
    let r = run(&sc);
    assert!(matches!(r.client_outcome, Some(Outcome::Failed(_))));
}

#[test]
fn server_gives_up_after_retries_when_client_vanishes() {
    let mut sc = Scenario::new(3, 5_000);
    sc.loss = 100;
    sc.server.max_retries = 3;
    sc.client.max_retries = 3;
    let r = run(&sc);
    assert_eq!(r.client_outcome, Some(Outcome::TimedOut));
    assert_eq!(r.server_outcome, None); // the RRQ never arrived
}

#[test]
fn server_times_out_when_acks_are_lost() {
    // Requests get through, but nothing the client sends later does: emulate by a server with
    // few retries and a client that stops answering (loss of everything after the RRQ is
    // approximated by 100% loss plus an injected RRQ).
    let mut sc = Scenario::new(3, 5_000);
    sc.loss = 100;
    sc.server.max_retries = 3;
    sc.client.max_retries = 0;
    let rrq = Packet::Rrq(tftpkit::Request {
        filename: "boot/file.bin".into(),
        mode: tftpkit::Mode::Octet,
        options: tftpkit::Options::new(),
    })
    .encode()
    .unwrap();
    sc.inject.push((
        1,
        common::addr("10.0.0.2:40000"),
        common::addr("10.0.0.1:69"),
        rrq,
    ));
    let r = run(&sc);
    assert_eq!(r.server_outcome, Some(Outcome::TimedOut));
    // 1 initial + 3 retransmissions of DATA 1
    assert_eq!(r.data_sent, 4);
}

#[test]
fn stray_tid_gets_error_5_and_transfer_survives() {
    let mut sc = Scenario::new(11, 4000);
    let stray = common::addr("10.0.0.9:1234");
    let ack = Packet::Ack { block: 1 }.encode().unwrap();
    let data = Packet::Data {
        block: 1,
        data: vec![1; 10],
    }
    .encode()
    .unwrap();
    for t in [3u64, 4, 5, 6] {
        sc.inject
            .push((t, stray, common::addr("10.0.0.1:50000"), ack.clone()));
        sc.inject
            .push((t, stray, common::addr("10.0.0.2:40000"), data.clone()));
    }
    let r = run(&sc);
    check_ok(&sc, &r);
    let errs = r
        .server_sent
        .iter()
        .filter(|(_, to, p)| {
            *to == stray
                && matches!(
                    p,
                    Packet::Error {
                        code: ErrorCode::UnknownTid,
                        ..
                    }
                )
        })
        .count();
    assert!(errs >= 1, "stray ACK was not answered with ERROR 5");
    assert!(r.client_sent.iter().any(|(_, p)| matches!(
        p,
        Packet::Error {
            code: ErrorCode::UnknownTid,
            ..
        }
    )));
}

#[test]
fn write_request_and_netascii_are_refused() {
    use tftpkit::{Mode, Options, Request, ServerConfig, ServerSession};
    let peer = common::addr("10.0.0.2:40000");
    let req = |mode| Request {
        filename: "x".into(),
        mode,
        options: Options::new(),
    };
    let (s, acts) =
        ServerSession::start(ServerConfig::default(), peer, Packet::Wrq(req(Mode::Octet)));
    assert!(s.is_done());
    assert!(matches!(
        &acts[0],
        tftpkit::ServerAction::Send {
            packet: Packet::Error {
                code: ErrorCode::AccessViolation,
                ..
            },
            ..
        }
    ));
    for m in [Mode::Netascii, Mode::Mail] {
        let (s, acts) = ServerSession::start(ServerConfig::default(), peer, Packet::Rrq(req(m)));
        assert!(s.is_done());
        assert!(matches!(
            &acts[0],
            tftpkit::ServerAction::Send {
                packet: Packet::Error {
                    code: ErrorCode::IllegalOperation,
                    ..
                },
                ..
            }
        ));
    }
}

/// The simulated network really drops and duplicates datagrams: a lossy run needs
/// retransmissions (more DATA than blocks) and still delivers the file; a duplicating run
/// still delivers each block exactly once.
#[test]
fn simulated_loss_and_duplication_are_exercised() {
    let timeout = std::time::Duration::from_millis(200);
    let scenario = |seed: u64, blocks: usize| {
        let mut sc = Scenario::new(seed, 64 * blocks);
        sc.client.blksize = Some(64);
        sc.client.timeout = timeout;
        sc.server.default_timeout = timeout;
        sc
    };
    let blocks = |sc: &Scenario| (sc.file.len() / 64 + 1) as u64;

    let clean = scenario(21, 300);
    let r = run(&clean);
    check_ok(&clean, &r);
    assert_eq!(
        r.data_sent,
        blocks(&clean),
        "no loss means no retransmission"
    );

    let mut lossy = scenario(21, 300);
    lossy.loss = 30;
    let r = run(&lossy);
    check_ok(&lossy, &r);
    assert!(
        r.data_sent > blocks(&lossy),
        "30% loss must force retransmissions, saw {} DATA for {} blocks",
        r.data_sent,
        blocks(&lossy)
    );

    // every datagram duplicated: the client sees each DATA twice and answers the repeat with
    // an extra ACK, so it emits more packets than on a clean network; the harness asserts it
    // still delivers no gap or repeat
    let calm = scenario(22, 50);
    let calm_r = run(&calm);
    let mut dup = scenario(22, 50);
    dup.dup = 100;
    let r = run(&dup);
    check_ok(&dup, &r);
    assert!(
        r.client_sent.len() > calm_r.client_sent.len(),
        "duplicated DATA must provoke extra ACKs: {} vs {}",
        r.client_sent.len(),
        calm_r.client_sent.len()
    );
}

/// The simulated network really reorders: with no loss and no duplication, a window of eight
/// blocks sent in one instant and jittered latency must make the client see a gap and re-ACK
/// the last in-order block (a repeated ACK number). With no jitter the same transfer never
/// repeats an ACK, so the repeat is caused by reordering and by nothing else.
#[test]
fn simulated_reordering_is_exercised() {
    let repeated_acks = |jitter_ms: u64, seed: u64| -> usize {
        let mut sc = Scenario::new(seed, 64 * 400);
        sc.client.blksize = Some(64);
        sc.client.windowsize = Some(8);
        sc.jitter_ms = jitter_ms;
        // far above any latency, so no timeout can stand in for reordering
        sc.client.timeout = std::time::Duration::from_secs(60);
        sc.server.default_timeout = std::time::Duration::from_secs(60);
        let r = run(&sc);
        check_ok(&sc, &r);
        let mut acks: Vec<u16> = r
            .client_sent
            .iter()
            .filter_map(|(_, p)| match p {
                Packet::Ack { block } => Some(*block),
                _ => None,
            })
            .collect();
        let total = acks.len();
        acks.dedup();
        total - acks.len()
    };
    for seed in 0..4u64 {
        assert_eq!(
            repeated_acks(0, seed),
            0,
            "seed {seed}: no jitter, no repeats"
        );
    }
    let with_jitter: usize = (0..4u64).map(|seed| repeated_acks(30, seed)).sum();
    assert!(with_jitter > 0, "jitter produced no reordering");
}
