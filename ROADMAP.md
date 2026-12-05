# tftpkit roadmap: the obligation matrix and the open decisions

Written 2026-12-05. `tftpkit` is a Rust workspace holding a sans-I/O TFTP library, split out of `pxekit-tftp`. `PLAN.md`
holds the scope and boundaries; `docs/sources.md` holds every source with its status; `docs/rfc-map.md` holds the RFC
spine with status checked through the `rfc_*` tools; `docs/migration.md` holds the move. Rows are
`Status | Obligation | Anchor | Test`, the grammar `projecthub sync` reads for Rust projects (the grammar of
`pxekit/ROADMAP.md`); the row id leads the Obligation cell and the milestone closes it.

Status:

- `[open]` not built **in this repository**; every named test is an `#[ignore]` stub in
  `crates/tftpkit/tests/roadmap_stubs.rs` whose reason names the row id, never deleted, moved to the owning module's
  tests when the row is built (a pointer stays here). The stub file does not exist yet: it is created with the first
  code change, together with the stubs, because this change writes documents only.
- `[ok]` the named tests exist **here**, passed here, and each was shown to fail when the behaviour it checks was broken
  once (`AGENTS.md`: a test that cannot fail is not a test). Nothing is `[ok]` yet: every row below is `[open]`.

Rows whose behaviour already exists in `pxekit-tftp` say so in the Obligation cell as "exists in pxekit-tftp: `<test
file>`". That is a statement about where the evidence will come from when the code moves, not credit: a row closes when
its test passes in this repository, after the move, with the break-it-once check repeated here. The test files named are
those under `D:\code\pxekit\crates\pxekit-tftp\tests` (`rfc_vectors.rs`, `server_behaviour.rs`, `client_behaviour.rs`,
`transfer_sim.rs`, `codec_fuzz.rs`, `sandbox_sweep.rs`), identified by file name from a directory listing, not by test
function: the functions were not read.

Anchors cite sources as listed in `docs/sources.md`. "(primarysource)" means the section was read through the `rfc_*`
tools on 2026-12-05. "(pxekit-tftp README)" means the claim is that crate's own statement of its behaviour and has not
been re-verified against its code. RFC 2347, 2348 and 2349 have **no section numbers** in the tool (their bodies sit
under "Abstract" with unnumbered headings); rows cite them by heading name and by the tool's paragraph refs. No number,
range or error code in a row comes from memory.

## Milestones

| Milestone | Ends with | Rows |
|---|---|---|
| M0 | plan, sources, RFC map, roadmap, migration plan written (this change) | `tftp.docs` |
| M1 | the move: `pxekit-tftp` source and tests copied in, gates green, existing behaviour closed | `tftp.noio`, `tftp.packets`, `tftp.request-bound`, `tftp.modes`, `tftp.options`, `tftp.blksize`, `tftp.timeout-tsize`, `tftp.windowsize`, `tftp.server.read`, `tftp.tid`, `tftp.sorcerer`, `tftp.retry-cap`, `tftp.wrq-refused`, `tftp.client.receive`, `tftp.client.oack`, `tftp.provider`, `tftp.sandbox.lexical`, `tftp.sandbox.fs`, `tftp.sim`, `tftp.hostile.truncate`, `tftp.hostile.fuzz`, `tftp.rollover` |
| M2 | rows the old crate does not prove | `tftp.hostile.amplify`, `tftp.errata`, `tftp.netascii` (if D1 says convert), `tftp.limits.memory` |
| M3 | pxekit depends on tftpkit and `pxekit-tftp` is gone | `mig.parity`, `mig.consumer`, `mig.remove`, `mig.roadmap-repoint` |
| M4 | publication, if the owner decides it | `pub.name`, `pub.metadata` |

## Rows

| Status | Obligation | Anchor | Test |
|---|---|---|---|
| [open] | `tftp.docs`: `docs/rfc-map.md` and `docs/sources.md` cite only what the `rfc_*` tools returned, with status and successor checked by `rfc_info`; re-run before every release and whenever a row's anchor changes (M0) | `AGENTS.md` (workspace); `docs/rfc-map.md` | none: a document check by hand; recorded in the map's header date |
| [open] | `tftp.noio`: the crate's default feature set has no dependencies, no socket, no clock, no thread, no randomness; `unsafe` stays forbidden by the lint table; `std` file access exists only in the `dirfs` feature, off by default. Exists in pxekit-tftp (README: "no dependencies, no `unsafe`") (M1) | `PLAN.md` boundaries; pxekit-tftp README | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_noio` (stub) |
| [open] | `tftp.packets`: RRQ, WRQ, DATA, ACK, ERROR and OACK encode and decode byte-exactly; opcodes 1 to 5 are RRQ, WRQ, DATA, ACK, ERROR, opcode 6 is OACK; the file name and mode are NUL-terminated; the DATA block number begins at 1; the DATA payload is zero to block-size bytes; an unknown opcode is a decode error. Exists in pxekit-tftp: `rfc_vectors.rs`, `codec_fuzz.rs` (M1) | RFC 1350 5 (paragraphs 1, 2, 6, 11, 15, 18); RFC 2347 "Packet Formats" paragraphs 6 and 19 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_packets` (stub) |
| [open] | `tftp.request-bound`: a request packet longer than 512 octets is refused; an option named twice in one request is refused; option names are compared case-insensitively and are reported lower-cased. Exists in pxekit-tftp (README) (M1) | RFC 2347 "Packet Formats" paragraph 16 and "Negotiation Protocol" paragraph 24 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_request_bound` (stub) |
| [open] | `tftp.modes`: mode is matched case-insensitively; `octet` is served byte-exact; `netascii` and `mail` are refused with the illegal-operation error (4) in v1 and the refusal is documented as a deviation from RFC 1350 5, which says a host receiving netascii data must translate it; behaviour changes only through D1. Exists in pxekit-tftp (README) (M1) | RFC 1350 1 paragraph 3 (mail mode "is obsolete and should not be implemented or used"; netascii is defined there) and 5 paragraph 6, Appendix I error table (primarysource); decision D1 | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_modes` (stub) |
| [open] | `tftp.options`: options are appended to the request; the server answers with an OACK holding exactly the options it recognises and accepts, never one the client did not request; an option it does not support is omitted and is not an error; with no accepted option the transfer starts with DATA 1 and no OACK; for a read the client confirms the OACK with ACK 0, or rejects with ERROR 8. Exists in pxekit-tftp: `server_behaviour.rs` (M1) | RFC 2347 "Negotiation Protocol" paragraphs 25 to 29, 36, 37 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_options` (stub) |
| [open] | `tftp.blksize`: the value is accepted from 8 to 65464 octets; the OACK value is no larger than the requested one; a value above the server's own maximum, including one above 65464, is answered with that maximum (policy; the OACK value is then no larger than the request, as RFC 2348 requires); a value below 8 is omitted; the end of a transfer is a DATA shorter than the block size, and a file that is an exact multiple of the block size ends with an empty DATA. Exists in pxekit-tftp (M1) | RFC 2348 "Blocksize Option Specification" paragraphs 10, 14, 15 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_blksize` (stub) |
| [open] | `tftp.timeout-tsize`: the codec accepts `timeout` 1 to 255 seconds, the default server grants only 1 to 60 (`ServerConfig::max_timeout_secs`, policy) and the OACK echoes the requested value unchanged or omits the option; on a read, `tsize` 0 in the request is answered with the file size in octets in the OACK (the code answers any decimal `tsize` value, which is policy); a file too large for the client may be refused by the client with error 3. Exists in pxekit-tftp (M1) | RFC 2349 "Timeout Interval Option Specification" paragraphs 10, 14; "Transfer Size Option Specification" paragraph 26 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_timeout_tsize` (stub) |
| [open] | `tftp.windowsize`: the value is 1 to 65535 blocks; the OACK value is no larger than the requested one; the sender sends the window of consecutive blocks before stopping for the ACK of the last block; on timeout the last received ACK sets the start of the next window; an out-of-sequence ACK restarts the window at the block after the one it names (RFC 7440 4 paragraph 4: "based on the ACK received out of sequence"; the code's choice of the following block is the natural reading, not quoted text); windowsize 1 behaves as RFC 1350; a window shorter than the negotiated size is the final window. Exists in pxekit-tftp: `server_behaviour.rs`, `transfer_sim.rs` (M1) | RFC 7440 3 paragraphs 7, 11, 13; 4 paragraphs 2 to 5 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_windowsize` (stub) |
| [open] | `tftp.server.read`: the read-transfer server state machine: events in (packet, file opened, bytes read, file failed, timeout, cancel), actions out (send, set timer, open, read, finish); the session never touches a file or a clock; the caller carries out `Open` and `Read`. Exists in pxekit-tftp: `server_behaviour.rs` (M1) | `PLAN.md` scope; pxekit-tftp README | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_server_read` (stub) |
| [open] | `tftp.tid`: a session is bound to the peer address and port; a packet from any other source is answered with ERROR 5 (unknown transfer ID) and does not disturb the transfer; the caller, not the crate, picks the server's port (random, per RFC 1350 4). Exists in pxekit-tftp: `server_behaviour.rs`, `client_behaviour.rs` (M1) | RFC 1350 4 paragraphs 2, 6, 7 and Appendix I error 5 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_tid` (stub) |
| [open] | `tftp.sorcerer`: the sender never resends the current DATA on receipt of a duplicate ACK; a duplicate or not-yet-sent ACK produces no output. Exists in pxekit-tftp: `server_behaviour.rs`, `transfer_sim.rs` (M1) | RFC 1123 4.2.3.1 paragraph 2 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_sorcerer` (stub) |
| [open] | `tftp.retry-cap`: a retransmission count is capped and reset on progress, and the transfer is aborted when it is exhausted; the default is stated in the configuration docs and is policy (the RFC gives an example of 6 per block or window, not a requirement). Exists in pxekit-tftp (README: `max_retries`) (M1) | RFC 7440 6 paragraphs 2 to 5 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_retry_cap` (stub) |
| [open] | `tftp.wrq-refused`: a write request is decoded and refused with the access-violation error (2); there is no write state machine. Exists in pxekit-tftp (README) (M1) | `PLAN.md` not built; RFC 1350 Appendix I error 2 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_wrq_refused` (stub) |
| [open] | `tftp.client.receive`: the client session delivers each block once, in order, with its offset; acknowledges per window and on the short final block; re-acknowledges the last in-order block once per gap; waits ("dallies") after the final block; locks to the source of the first reply, which must come from the server's address. Exists in pxekit-tftp: `client_behaviour.rs` (M1) | RFC 1350 4, 6; RFC 7440 4 paragraphs 2, 4 (primarysource); pxekit-tftp README for the dally and the lock | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_client_receive` (stub) |
| [open] | `tftp.client.oack`: the client refuses with ERROR 8 an OACK that holds an option it did not request, a block size or window size larger than it asked for, or a timeout different from the one it asked for. Exists in pxekit-tftp: `client_behaviour.rs` (M1) | RFC 2347 "Negotiation Protocol" paragraph 37; RFC 2348 paragraph 14; RFC 7440 3 paragraph 11; RFC 2349 paragraph 14 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_client_oack` (stub) |
| [open] | `tftp.provider`: `FileProvider` and `FileReader` are the only file boundary; `MemoryFiles` implements them for tests; a failure from the provider is mapped to a TFTP error code from RFC 1350 Appendix I and never to a panic; the mapping table is written down when the code is read in M1. Exists in pxekit-tftp: `server_behaviour.rs` (M1) | RFC 1350 Appendix I (primarysource); pxekit-tftp README | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_provider` (stub) |
| [open] | `tftp.sandbox.lexical`: the pure name check refuses an empty name, one over the length limit, an absolute name, `..` and `.` components, empty components, backslash, colon, NUL, control characters, characters Windows forbids, non-ASCII, a trailing dot or space, and the Windows reserved device names with or without an extension; it runs in the session before any `Open` action. Exists in pxekit-tftp: `sandbox_sweep.rs` (M1) | `PLAN.md` hostile input; RFC 1123 4.2.3.4 (a server SHOULD include configurable access control over what pathnames are allowed; primarysource); pxekit-tftp README (the character list is that crate's choice, not an RFC's) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_sandbox_lexical` (stub) |
| [open] | `tftp.sandbox.fs`: with the `dirfs` feature, `DirFiles` refuses symbolic links and Windows reparse points component by component, checks the canonical result is under the canonical root, and re-runs the lexical check; `LinkPolicy::WithinRoot` allows links that stay inside; the time-of-check to time-of-use residual risk and the symlink-test skip on Windows without privilege are documented. Exists in pxekit-tftp: `sandbox_sweep.rs` (M1) | pxekit-tftp README and `sandbox.rs` module documentation | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_sandbox_fs` (stub) |
| [open] | `tftp.sim`: the in-memory network (loss, duplication, reordering, fake clock) that drives a real server session against a real client session ships with the crate as test support and is used by the transfer tests. Exists in pxekit-tftp: `tests/common/mod.rs`, `transfer_sim.rs` (M1) | pxekit-tftp README "Tests" | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_sim` (stub) |
| [open] | `tftp.hostile.truncate`: every prefix of every valid packet decodes to an error or a shorter reading, never a panic. Exists in pxekit-tftp: `codec_fuzz.rs` (M1) | `PLAN.md` hostile input | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_hostile_truncate` (stub) |
| [open] | `tftp.hostile.fuzz`: seeded random and mutated packets, option strings and file names fed to the codec, the server session and the sandbox never panic and never allocate from an unchecked field; the iteration count is scaled by an environment variable and the default run is short. Exists in pxekit-tftp: `codec_fuzz.rs`, `sandbox_sweep.rs` (README: `PXEKIT_FUZZ_ITERATIONS`, renamed here) (M1) | `PLAN.md` hostile input | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_hostile_fuzz` (stub) |
| [open] | `tftp.rollover`: a transfer that needs more than 65535 blocks has defined behaviour chosen by D2: logical block numbers are 64-bit and the wire value is the block number modulo 65536 with ACKs mapped back relative to the last acknowledged block, or `Rollover::Refuse` refuses such a transfer with error 3; the choice is a constant of the configuration and is documented as outside the RFCs. Exists in pxekit-tftp (README) (M1) | owner decision D2; `rfc_grep` of RFC 1350 for 65535, 65536, roll, wrap, overflow, largest, maximum found nothing, and of RFC 7440 found only the windowsize range and the retry example (primarysource, 2026-12-05); RFC 2347, 2348 and 2349 were read through their option text and say nothing either | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_rollover` (stub) |
| [open] | `tftp.hostile.amplify`: a reply to a request is never larger than a stated multiple of the request, a malformed or refused request is answered with one error packet at most, and the crate never answers an error packet with an error packet. **Known failing today**, found by reading the code (server `server.rs` and client `client.rs` answer a stranger's ERROR with ERROR 5, a malformed datagram with ERROR 4, and a spoofed option-less RRQ gets a window of DATA): the fix is a change of behaviour and needs its own decision, so the test lands `#[ignore]`d with this row id. Not in pxekit-tftp (its row is `boot.hostile.amplify`, `[open]`) (M2) | `pxekit/ROADMAP.md` `boot.hostile.amplify`; RFC 1350 5 paragraph 18 (an error packet is an acknowledgment, primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_hostile_amplify` (stub) |
| [open] | `tftp.timer`: the `Timeout` event is documented truthfully: the session has no timer identifier, so a `Timeout` the caller did not mean (a stale firing) resends the window and spends a retry; the caller must cancel the previous timer on every `SetTimer`; a test shows the retry is spent. Found by reading the code (the old doc said stale firings are harmless) (M2) | `src/server.rs` `ServerEvent::Timeout`; RFC 7440 6 paragraph 2 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_timer` (stub) |
| [open] | `tftp.errata`: the end-of-transfer rule is a DATA shorter than the block size, independent of the datagram length, because the two verified errata for RFC 1350 section 6 disagree with each other (4971 says 512, 7167 says 524, the text says 516) and the section's prose says 0 to 511 bytes of data; the test names both errata ids. Exists in pxekit-tftp (README) (M2) | RFC 1350 6; errata 4971, 7167 (primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_errata` (stub) |
| [open] | `tftp.limits.memory`: memory per transfer is bounded by configuration (`max_window_bytes`, `max_file_size`, `max_name_len`, `max_blksize`, `max_windowsize`) and a test shows the bound holds for the largest allowed window. Exists in pxekit-tftp (README: limits) (M2) | `PLAN.md` hostile input; RFC 3617 5 paragraph 2 (bounds of transfers should be checked, primarysource) | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_limits_memory` (stub) |
| [open] | `tftp.netascii`: decided (D1): netascii and mail are refused with error 4 and never converted; the README states the deviation from RFC 1350 5 paragraph 6 and that mail is obsolete per RFC 1350 1 paragraph 3; a request in either mode never opens a file. Same evidence as `tftp.modes` plus a test that no `Open` action precedes the refusal | RFC 1350 1 paragraph 3, 5 paragraph 6 (primarysource); decision D1 | `crates/tftpkit/tests/roadmap_stubs.rs::tftp_netascii` (stub) |
| [open] | `mig.parity`: every test that runs against `pxekit-tftp` at the freeze commit (`docs/migration.md` step 2) runs against `tftpkit` without a change to its assertions, and passes (M3) | `docs/migration.md` | `crates/tftpkit/tests/roadmap_stubs.rs::mig_parity` (stub) |
| [open] | `mig.consumer`: `pxeserve` builds and its simulated end-to-end test passes with `tftpkit` as its TFTP dependency (M3) | `docs/migration.md`; `pxekit/ROADMAP.md` `srv.transport`, `srv.simclient` | `crates/tftpkit/tests/roadmap_stubs.rs::mig_consumer` (stub; the evidence is a run in pxekit) |
| [open] | `mig.remove`: `crates/pxekit-tftp` is deleted from pxekit in the same change that switches the dependency, so there is never a second copy of the code (M3) | `docs/migration.md` | `crates/tftpkit/tests/roadmap_stubs.rs::mig_remove` (stub; the evidence is a pxekit commit) |
| [open] | `mig.roadmap-repoint`: pxekit's `tftp.*` rows are replaced by pointers to the rows here, no row is dropped without a pointer, and `docs/rfc-map.md` in pxekit points to this repository for TFTP (M3) | `docs/migration.md` | `crates/tftpkit/tests/roadmap_stubs.rs::mig_roadmap_repoint` (stub; the evidence is a pxekit commit) |
| [open] | `pub.name`: `tftpkit` is checked on crates.io and trademarks by the owner and `publish = false` is removed only after (M4) | `crates/tftpkit/Cargo.toml` comment; owner decision D4 | none: the owner's check, recorded here |
| [open] | `pub.metadata`: the manifest has a real description, repository, keywords and categories, a README that states the security stance of RFC 3617 5 and the not-built list, and `cargo doc --no-deps` passes with no warnings (M4) | `AGENTS.md` commands | `crates/tftpkit/tests/roadmap_stubs.rs::pub_metadata` (stub) |

## Owner decisions

- **D1, netascii and mail.** `pxekit-tftp` serves octet only and refuses `netascii` and `mail` with error 4, while
  `pxekit/ROADMAP.md` row `tftp.modes` says netascii is "served with the conversion the RFC defines". The two documents
  disagree and the code follows the first. Choose: keep refusing (recommended: no boot ROM is known here to ask for
  netascii, and conversion is code to get wrong, so the row `tftp.netascii` is deleted with this decision recorded), or
  convert. Either way the deviation from RFC 1350 5 paragraph 6 is documented.
- **D2, block-number rollover.** The RFCs read for this plan do not say what follows block 65535 (`rfc_grep` of RFC
  1350 and RFC 7440, and a read of the option text of RFC 2347 to 2349; see the row). Current behaviour: wrap, with `Rollover::Refuse` as the strict alternative. Choose the
  default (recommended: keep wrap, since a boot image over 65535 blocks at block size 512 is only 32 MiB; Refuse as the
  documented switch). This is `pxekit` D4 inherited; the answer is recorded in both repositories.
- **D3, where the sandbox lives and who else uses it.** `pxekit/ROADMAP.md` `srv.sandbox` wants one sandbox for TFTP and
  HTTP names. Recommended: `tftpkit` keeps the sandbox and the `dirfs` feature (they are written against TFTP's
  hostile name), `pxeserve` depends on `tftpkit` with `dirfs` and uses it for HTTP targets too, and the HTTP core crate
  stays dependency-free. The alternative, a third crate for names and files, is justified only if a second project (not
  pxekit) wants it.
- **D4, how pxekit depends on tftpkit, and the name.** The projects are sibling repositories with no remote. Options: a
  relative path dependency (works on this machine and breaks any CI that checks out one repository), a git dependency
  once a remote exists, or publication. Recommended: path dependency now, switching to git or crates.io when the owner
  creates remotes; `publish = false` stays until the name check (`pub.name`) is run. Also confirm the name.
- **D5, history.** Keep the `pxekit-tftp` history in `tftpkit` (`git subtree split` of the directory, then merge) or start
  from one copy commit that names the pxekit commit it came from. Recommended: the one copy commit, since the code was
  written by several agents in few commits and the pxekit history stays where it is; choose subtree split if the commit
  trail matters.
- **D6, client in or out.** The client session is used by the tests as the peer of the server and is a small receive
  state machine. Recommended: keep it (rows `tftp.client.*`); the alternative is a `testkit` feature that is not part of
  the public API.
- **D7, `no_std`.** The core needs only `alloc`; only `dirfs` needs `std`. Recommended: not now (no consumer asks and it
  adds a feature matrix to every gate); revisit if a firmware-side user appears.
- **D8, the old crate name.** Recommended: delete `pxekit-tftp` outright (`mig.remove`); the only consumer found is
  `pxeserve` (`crates/pxeserve/Cargo.toml`). Alternative: leave a re-export crate for one release, which keeps a second
  name for the same code and is not recommended.

## Decisions taken

The delegating instruction of 2026-12-05 was "research, decide, implement"; these are the decisions made under it, each
the recommendation above unless stated. Any of them can be reversed by the owner; none is a statement about an RFC.

- **D1 decided: refuse.** netascii and mail are refused with error 4. Mail is "obsolete and should not be implemented or
  used" (RFC 1350 1 paragraph 3); netascii conversion is not built and the deviation from RFC 1350 5 paragraph 6 is
  documented. `tftp.netascii` records it.
- **D2 decided: wrap by default, `Rollover::Refuse` as the switch**, as the code does. The default is labelled outside the
  RFCs.
- **D3 decided: the sandbox and `dirfs` live here**, `dirfs` off by default (done: the feature gates `fs`, `LinkPolicy` and
  `resolve_under`; the tests enable it through a self dev-dependency). The `pxeserve` use for HTTP is a pxekit change.
- **D4 decided: path dependency now** (first-party, sibling repositories, no remote), `publish = false` stays.
- **D5 decided: one copy commit** naming the pxekit commit it came from (`9b46593`, HEAD of pxekit at the copy; the crate's
  last commit there is `578bfae`).
- **D6 decided: keep the client** in the public API.
- **D7 decided: no `no_std`.**
- **D8 decided: delete `pxekit-tftp` outright** when pxekit switches (`mig.remove`); that is pxekit's change, not made here.
