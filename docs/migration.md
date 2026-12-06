# Migration: pxekit depends on tftpkit

Written 2026-12-05. Nothing in this file has been done. It moves `D:\code\pxekit\crates\pxekit-tftp` (about 4,400 lines,
`wc -l` over `src`, `tests` and `tests/common`) into this repository and makes `pxekit` depend on it. It is ordered
**after pxekit's end-to-end stack passes**, because pxekit's agents are still editing the crate and because the
end-to-end test is the strongest evidence that the move changed nothing.

Owner decisions this plan uses are in `ROADMAP.md`: D1 (netascii), D2 (rollover), D3 (sandbox home), D4 (how pxekit
depends on tftpkit), D5 (history), D8 (the old crate's name). Defaults below are the recommendations there.

## Step 0, now: documents only

`PLAN.md`, `ROADMAP.md`, `docs/*.md` in this repository. No file in pxekit is touched, no code is copied.

## Step 1, the gate: pxekit's stack passes

Do not start step 2 until all of these hold in pxekit, checked by running them, not by reading `ROADMAP.md` (its `tftp.*`
rows are still `[open]` stubs while the crate exists):

1. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `cargo doc --no-deps` pass at the
   pxekit workspace (the four commands of its `AGENTS.md`).
2. The simulated end-to-end test of `pxeserve` (rows `srv.transport` and `srv.simclient`) passes with `pxekit-tftp`
   serving a boot file to a simulated client.
3. No agent has an uncommitted change under `crates/pxekit-tftp` (`git -C D:\code\pxekit status --short crates/pxekit-tftp`
   is empty) and none has announced work there; ask the owner or the sibling sessions, since the board shows who is
   in the tree.
4. Owner decisions D1 and D2 are answered, because they change the code that is copied (netascii, rollover default).

## Step 2: freeze and record

In pxekit, on the branch the owner names, record the commit hash of the freeze in this repository's `docs/migration.md`
(a line under this heading: `Frozen at pxekit <hash>, <date>, <line counts>`). From that moment `crates/pxekit-tftp` takes
no changes except by this plan; a fix found later is made in `tftpkit` after step 3, and pxekit takes it by the
dependency.

## Step 3: copy into tftpkit

**Done 2026-12-05 (tftpkit `d2929d2`)**, on the owner's "implement" instruction and before step 1 was met, because the copy only reads pxekit. Copied from pxekit `9b46593` (the crate's last commit there is `578bfae`; `git status` of the crate was clean). Not done: step 4, which stays gated on step 1. A diff of `pxekit-tftp` against this copy at the freeze is the drift check; changes made in pxekit after `9b46593` are not here.

1. Check `git rev-parse --show-toplevel` is `D:/code/tftpkit` before every commit here.
2. Per D5: either `git subtree split -P crates/pxekit-tftp` in pxekit and merge the result here, or one commit here that
   copies the files and names the pxekit freeze hash in its message (default).
3. Place `src/*` under `crates/tftpkit/src/`, keeping module names; `tests/*` and `tests/common/` under
   `crates/tftpkit/tests/`; keep `lib.rs` to declarations and re-exports (`docs/layout.md`).
4. Rename what names the old project: the crate (`tftpkit`), the environment variable the README calls
   `PXEKIT_FUZZ_ITERATIONS` (a new name, documented; the old name is not honoured), the README, doc comments that say
   `pxekit`. Do not change behaviour in this step.
5. Put `fs` behind a `dirfs` feature (off by default) if it is not one already; the `std` use stays there (`tftp.noio`).
6. Create `crates/tftpkit/tests/roadmap_stubs.rs` with one `#[ignore]` stub per `[open]` row that has no test yet, each
   reason naming its row id.
7. Do not add a dependency; if one is proposed, the commit message says why (`AGENTS.md`).
8. Gates, from `D:\code\tftpkit` only: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
   `cargo doc --no-deps`. If clippy's `pedantic` table (set in this workspace's `Cargo.toml`) differs from pxekit's, fix
   the findings, do not relax the table. Never run a formatter outside this directory.
9. For each M1 row: break the behaviour once, watch its test fail, revert, then mark the row `[ok]` in the same change
   (`mig.parity` needs the same tests to pass with assertions unchanged).

## Step 4: switch pxekit

One change in pxekit, so there is never a second copy (`mig.remove`):

1. `crates/pxeserve/Cargo.toml`: replace `pxekit-tftp = { path = "../pxekit-tftp" }` with the dependency D4 names (path
   `../../../tftpkit/crates/tftpkit` by default) and the `dirfs` feature if `pxeserve` needs the file-system resolver.
2. Rename imports: `pxekit_tftp::` becomes `tftpkit::`.
3. Delete `crates/pxekit-tftp` (D8). Update the workspace `members` if it is not a glob, and `Cargo.lock`.
4. Run pxekit's four commands and the end-to-end test from step 1; both must match the step 1 result.
5. Update, in the same change: `PLAN.md` layering table (the `pxekit-tftp` row becomes "external: `tftpkit`"), the
   `crates/pxekit/tests/roadmap_stubs.rs` stubs for `tftp.*` rows (each stub is deleted only with its ROADMAP row
   replaced by a pointer), `ROADMAP.md` (each `tftp.*` row becomes `| [moved] | ... | see tftpkit ROADMAP <id> |` or the
   grammar the owner says `projecthub sync` accepts; ask rather than guess, since `[moved]` is not a status defined in
   that file), `docs/rfc-map.md` and `docs/sources.md` (a pointer to this repository for TFTP; the RFC rows stay, since
   `pxeserve` still cites them for `hv.*`), and `docs/plan.md` ("Depends on" gains `tftpkit`).
6. A path dependency on a sibling repository breaks any CI that checks out only pxekit: say so in the commit message
   and record D4's answer in `docs/plan.md`.

**API change since the copy:** `ServerEvent::Malformed` and `ClientEvent::Malformed` gained a `was_error: bool` field (`tftp.hostile.amplify`). When `pxeserve` switches in step 4 it must pass `tftpkit::packet::is_error_datagram(&datagram)` where it builds those events; the pxekit simulated transport has the same call site. `DecodeError::to_error_packet` now has a fixed message, not the error text.

## What stays in pxekit (the list is in `PLAN.md`)

`pxeserve` sockets and clock, `srv.*` rows, `hv.*` and `tftp.firmware-quirks`, `boot.hostile.*` shared rows (each gains a
pointer to the `tftp.hostile.*` row here). pxekit's row `tftp.firmware-quirks` and the fixtures behind it keep testing
TFTP through `pxeserve`; they are not copied here until a fixture is in a form that needs no Hyper-V host.

## Rollback

Until step 4 is committed, rollback is deleting this repository's copy: pxekit is untouched. After step 4, rollback is
`git revert` of that one pxekit commit, which restores `crates/pxekit-tftp`; fixes made in `tftpkit` since the freeze
would have to be carried back by hand, so step 4 should follow step 3 closely (same day, same agent).

## Risks

- **Drift while waiting.** pxekit agents may change `pxekit-tftp` after this plan was written (they were editing at the
  time of writing). Step 2 re-measures; a diff of the crate between the hash this plan read (none was recorded: read
  as files on 2026-12-05) and the freeze is reviewed before copying, for any change that adds a dependency, a feature or a
  public item.
- **Policy vs RFC.** The crate's README lists choices that are its own. Copying them into a library with its own users
  makes them public API promises; each is labelled policy in its row and configurable where it is a limit.
- **Test names.** Rows name test files, not functions, because the functions were not read. Step 3.9 replaces file names
  with `file::function` anchors as each row closes.
- **Path dependency across repositories** (D4), noted in step 4.6.

## Reconciliation with pxekit main (085c63e), 2026-12-05

`pxekit-tftp` changed after the copy of `9b46593`: the sweep fixes H1 to H3 (`d33a31d`, `04bbb03`) and the move of the
file-system half to `pxeserve` (`ee17daa`). **tftpkit is the source of truth**; both sides were merged into it, local
only. tftpkit HEAD after this change is recorded in the commit that adds this section.

### What came from pxekit into tftpkit
- H1: a stray ERROR from a stranger gets no reply, server and client (tftpkit already had this from `tftp.hostile.amplify`).
- H2: `is_replyable` (crate-private, `server.rs`): no reply to a broadcast, multicast or unspecified address or to port 0;
  `ServerSession::start` refuses such a peer with `Outcome::Refused("unusable source address")` and no actions but `Finish`;
  the client applies it to stray replies; `Malformed` datagrams from such a source get no reply.
- H3: `negotiate_read` answers each option once and the first usable value of a repeated option wins.
- Tests: `hostile_client.rs`, `hostile_codec.rs`, `hostile_options.rs`, `hostile_sandbox.rs`, `hostile_server.rs`,
  `common/hostile_rig.rs`; from `pxeserve/tests`: `sandbox_fs.rs` and `hostile_sandbox.rs` (here `hostile_sandbox_fs.rs`),
  retargeted at `tftpkit::fs::DirFiles` and `tftpkit::sandbox::{LinkPolicy, resolve_under}` under the `dirfs` feature.
  One pxekit assertion was changed on purpose (below). The sweep record is `docs/sweeps/pxekit-tftp-sweep.md`.

### What stayed from tftpkit (pxekit lacks it)
- `was_error` on the `Malformed` events and `packet::is_error_datagram`; `DecodeError::to_error_packet` has the fixed message
  `bad packet` (`tftp.hostile.amplify`).
- An ERROR as the **first** packet gets no reply (`Outcome::Refused("error packet instead of a request")`); pxekit answered it
  with ERROR 4. The pxekit test `hostile_server::refusals_are_one_short_error_each` had that case; here it is the separate test
  `an_error_as_the_first_packet_gets_no_reply`.
- A negotiated `blksize` is capped to `max_window_bytes` (never below 8). pxekit's own bound (`max(max_window_bytes, blksize)`)
  still holds.
- The doc of `ServerEvent::Timeout` is truthful (a stale firing spends a retry); `tftp.timer`.
- The `dirfs` feature (see below) and the extra evidence tests (`option_ranges.rs`, `fuzz_read_path.rs`, `roadmap_evidence.rs`,
  `noio.rs`, `readme_in_sync.rs`).

### The API differences pxekit must absorb
| Item | pxekit-tftp at 085c63e | tftpkit |
|---|---|---|
| Crate and import path | `pxekit_tftp::...` | `tftpkit::...` (same item names) |
| `DirFiles` | removed from pxekit-tftp; `pxeserve::files::DirFiles` | `tftpkit::fs::DirFiles`, feature `dirfs` (off by default) |
| `LinkPolicy`, `resolve_under` | `pxeserve::files` | `tftpkit::sandbox::{LinkPolicy, resolve_under}`, feature `dirfs` |
| `validate_name`, `SandboxError`, `FileProvider`, `FileReader`, `FileError`, `MemoryFiles` | in `pxekit_tftp` | same, always available |
| `ServerEvent::Malformed { from, error }` | two fields | `{ from, error, was_error: bool }`; pass `tftpkit::packet::is_error_datagram(&datagram)` |
| `ClientEvent::Malformed { from, error }` | two fields | `{ from, error, was_error: bool }`, same call |
| `DecodeError::to_error_packet` message | the error text | fixed `bad packet` |
| ERROR as the first packet | ERROR 4 reply | no reply, `Refused` |
| Negotiated `blksize` | up to `max_blksize` | also at most `max_window_bytes` |
| Fuzz scaling variable | `PXEKIT_FUZZ_ITERATIONS` | `TFTPKIT_FUZZ_ITERATIONS` |

The code in `pxeserve/src/files.rs` and tftpkit's `fs.rs` plus the `dirfs` half of `sandbox.rs` is the same apart from imports
and the feature gates (compared on 2026-12-05 by sorted, comment-stripped line sets: the only differences were the `use` lines
and the `#[cfg(feature = "dirfs")]` attributes).

### What pxekit and pxeserve must change (the switchover, not done here)
1. `crates/pxeserve/Cargo.toml` and `crates/pxekit-fixtures/Cargo.toml`: replace `pxekit-tftp = { path = "../pxekit-tftp" }`
   with `tftpkit = { path = "../../../tftpkit/crates/tftpkit", features = ["dirfs"] }` (pxeserve; fixtures needs no feature).
2. Rename `pxekit_tftp::` to `tftpkit::` in: `pxeserve/src/files.rs`, `src/server.rs` (two config references and docs),
   `src/server/files.rs`, `src/server/tftp.rs`, `src/simclient.rs`, `tests/hostile_sandbox.rs`, `tests/sandbox_fs.rs`,
   `tests/server_loopback.rs`, `tests/simclient.rs`, and `pxekit-fixtures/tests/synthetic.rs`.
3. Add `was_error` at the three `Malformed` construction sites: `pxeserve/src/server/tftp.rs:328`,
   `pxeserve/src/simclient.rs:736`, `pxeserve/tests/server_loopback.rs:218`. Where the datagram bytes are in scope pass
   `tftpkit::packet::is_error_datagram(&bytes)`.
4. Choose for the file-system half (recommended A): **A** delete `pxeserve/src/files.rs` and its two test files and use
   `tftpkit::fs::DirFiles` (one copy of the security-critical code; tftpkit's `sandbox_fs.rs` and `hostile_sandbox_fs.rs` are
   those tests); **B** keep `pxeserve::files` and not enable `dirfs` (two copies; a fix must be made twice).
5. Delete `crates/pxekit-tftp` (including its tests, which now live here), remove it from workspace and lint-allow lists,
   repoint the `tftp.*` ROADMAP rows, `docs/sweeps/tftp.md` and `docs/rfc-map.md`; keep `pxekit/PLAN.md` honest: the
   "only pxeserve touches the file system" line is still true under option B and true under option A only if
   `dirfs` is described as pxeserve's chosen provider.
6. Run pxekit's four gates and `cargo test -p pxeserve` before and after; the simulated end-to-end test must give the same
   result.

### Further differences after the 2026-12-05 review (commit `647c884`)
- `windowsize` is granted and requested at most 32767 (`tftpkit::packet::MAX_SAFE_WINDOWSIZE`); pxekit-tftp granted up to 65535. Any pxekit test or fixture that asks for a window above 32767 expects the smaller answer.
- A provider's `FileError::Other` text reaches the peer truncated to 64 octets with control characters dropped.
- IPv4-mapped IPv6 broadcast, multicast and unspecified sources are refused like their IPv4 forms (a dual-stack `pxeserve` socket reports IPv4 peers that way).
- A client that has acknowledged the final block ends `Completed` on a damaged datagram, and after `max_retries` re-ACKs of retransmitted final blocks; the re-ACKs set no timer.
- `DirFiles::with_max_name_len(n)` exists; pass `ServerConfig::max_name_len`.

### Step 4 status, 2026-12-06

Done by the pxekit session in pxekit commit `de1ce40` (`Switch pxekit onto the sibling crates tftpkit and dhcpkit`): `crates/pxekit-tftp` deleted, `pxeserve` and `pxekit-fixtures` depend on tftpkit by path, the three `Malformed` sites pass `was_error`. Checked here by running `cargo test -p pxeserve -p pxekit-fixtures` in pxekit at `b2a2321` against tftpkit `3edd1c5`: 228 passed. Open: pxekit's `tftp.modes` row still describes netascii conversion (decision D1 here: refuse); pxekit's path dependency on a sibling repository breaks CI that checks out only pxekit, as its own commit notes.
