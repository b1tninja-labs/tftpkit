# tftpkit mutation sweep, 2026-12-05

A subagent wrote 248 single-token mutants by hand (comparisons, off-by-one constants, `&&` and `||` swaps, deleted
guards, changed literals, early returns) over `block`, `client`, `config`, `fs`, `options`, `packet`, `sandbox` and
`server`, ran the whole suite against each in a copy outside the repository, and restored the copy. The sweep ran on
the snapshot at commit `0c06c5f`; the later fixes (`647c884`) were not re-swept, so line numbers below are from that
snapshot and a few survivors may since have changed.

| | |
|---|---|
| mutants run | 247 (one re-issued) |
| killed | 209 |
| survived | 38 |
| survivors that are equivalent | 14 |
| survivors that were real gaps | 24 |
| gaps closed by `mut_*.rs` tests (each failed on its mutants, passed on the original) | 23 |
| gaps still without a test | 1 (`fs.rs:64`, `SandboxError::Io` mapped to `AccessDenied`: needs an I/O fault other than not-found) |

Tests added: `mut_fs_read_at.rs`, `mut_config_defaults.rs`, `mut_client_dally.rs`, `mut_client_late_oack.rs`,
`mut_client_dup_ack_suppress.rs`, `mut_client_empty_final.rs`, `mut_client_midwindow_timer.rs`,
`mut_server_stray_events.rs`, `mut_packet_error_datagram.rs`, `mut_sandbox_dangling_link.rs` (all from the sweep) and
`mut_client_retries_after_oack.rs` (written here for `client.rs:356`, proven by deleting the reset).

The equivalent survivors, with the reason each cannot change behaviour, are: `block.rs:26` (`% 65536` always fits a
u16), `client.rs:251`, `331`, `343`, `config.rs:47` (the range check already rejects 0), `fs.rs:47` and `75` (on Windows),
`options.rs:24`, `sandbox.rs:179` (on Windows a symlink is a reparse point), `server.rs:210`, `419`, `423`, `464`, `481`.

Not covered: `provider.rs`, `lib.rs`, code under `#[cfg(test)]`, `Display` strings and documentation.

## Second pass, 2026-12-13: code changed after the first sweep

70 more mutants on the review fixes and the Rust 1.85 rewrite: 51 killed by the existing tests, 19 survived, none equivalent, and each of the 19 is now killed by `mut_post_review.rs`. That includes the one gap left above (`fs.rs`, `SandboxError::Io`): it needs no fault injection, a 256-character name with a raised length limit reaches it on Windows and Linux.

Noticed, not changed: a request for `file/x`, where `file` is a regular file, is answered "file not found" on Windows and "i/o error" on Linux.
