# tftpkit plan

Written 2026-12-05. `tftpkit` is a sans-I/O TFTP library: a packet codec, the option extensions, a server read-transfer
state machine, a client receive state machine and a file-name sandbox, with no sockets, clocks, files or runtime in the
core. It is the code of `pxekit-tftp` (`D:\code\pxekit\crates\pxekit-tftp`) given its own repository, so that it can be
used, versioned and tested apart from the network-boot lab it grew in. `ROADMAP.md` holds the rows, `docs/sources.md` the
sources, `docs/rfc-map.md` the RFC spine, `docs/plan.md` the portfolio position and `docs/migration.md` the move.

**State today: scaffold.** `crates/tftpkit` holds a `name()` function and a smoke test. Nothing below is built here yet;
the behaviour described is the behaviour of `pxekit-tftp` (about 4,400 lines of source and tests at 2026-12-05, written
by other agents who are still editing it). Per `D:\code\AGENTS.md`, nothing is moved until `docs/migration.md` step 1 is
met. Statements about what `pxekit-tftp` does are taken from its README and a read of its module list and public API;
they are not re-verified here, and each row in `ROADMAP.md` is `[open]` until its test has run in this repository.

## Scope

- **Codec** (`packet`): RRQ, WRQ, DATA, ACK, ERROR and OACK encode and decode byte-exactly; option names compared
  case-insensitively; a request longer than the stated maximum is refused; an option given twice is refused; every decode
  failure is a typed error, never a panic (RFC 1350 section 5; RFC 2347).
- **Options** (`options`): `blksize`, `tsize`, `timeout` (RFC 2348, RFC 2349) and `windowsize` (RFC 7440), with the
  negotiation rules each RFC states and a policy layer (server maximums) that is this crate's choice and is labelled so.
- **Server session** (`server`): one session per client request, driven by events (packet in, file opened, bytes read,
  timer fired) and answering with actions (send, set timer, open, read, finish). Read transfers only. Windowed sending,
  retransmission from the last acknowledged block, a retry cap, a bound on memory per transfer, and the
  Sorcerer's-Apprentice fix (RFC 1123 4.2.3.1).
- **Client session** (`client`): the same shape, receiving: in-order delivery exactly once, acknowledgement per window,
  validation of the server's OACK, and the first-reply source lock.
- **File boundary** (`provider`): the `FileProvider` / `FileReader` traits the session talks to, plus `MemoryFiles` for
  tests. The session never touches a file; the caller does.
- **Sandbox** (`sandbox`, and `fs` behind a feature): a pure lexical check of a hostile TFTP file name that the session
  runs before asking for any file, and a file-system resolver that refuses symbolic links and Windows reparse points and
  checks the canonical result is under the root.
- **Test harness**: the lossy, duplicating, reordering in-memory network that runs a real server session against a real
  client session. It is what makes the sans-I/O claim testable, and it moves with the crate (`tftp.sim`).

## Boundaries

- The core is sans-I/O: bytes and events in, bytes and actions out; no sockets, no clocks, no randomness, no threads, no
  async runtime, no dependencies (`tftp.noio`). The caller owns UDP, port 69, choosing a fresh port per request (RFC 1350
  section 4: a transfer identifier "should be randomly chosen"), timers, and the minimum inter-packet delay RFC 7440
  section 6 mentions.
- The `fs` module is the one place that touches the file system, it is behind a Cargo feature that is off by default, and
  it is a convenience: any caller may implement `FileProvider` itself.
- `tftpkit` knows nothing of PXE, DHCP, boot file names or architecture. A boot file is a name and a length.
- It serves bytes and never reads what it serves. Image formats are other projects' (`pekit`, `vmlinuxkit`, `bootkit`).
- It does not decide what a lab or a site may serve. The root, the allow-list and the limits are the caller's; the crate
  provides the mechanisms and safe defaults.

## What stays in pxekit

`pxekit` keeps everything that is network-boot policy or I/O around TFTP, and after the move it depends on `tftpkit`
(`docs/migration.md`):

- **`pxeserve`**: the UDP sockets (port 69 and the per-request ports), the clock, the choice of random ports,
  `srv.ports`, `srv.limits` (concurrent transfers, total transfer time), `srv.log`, `srv.transport` and the simulated
  transport, `srv.shutdown`. It also owns the decision which directory is served and the single use of the sandbox that
  covers HTTP targets as well (`srv.sandbox`).
- **`pxekit-dhcp`**: option 66 and bootfile naming, PXE and ProxyDHCP. TFTP only ever sees a file name.
- **`hv.*` and `tftp.firmware-quirks`**: the captured Hyper-V fixtures and the tests that replay them. A fixture is
  pxekit evidence; the crate that passes it is `tftpkit`. The rows stay in `pxekit/ROADMAP.md` and test `tftpkit` through
  `pxeserve`.
- **`boot.hostile.*` shared rows**: the cross-protocol rows (`boot.hostile.truncate`, `.fuzz`, `.amplify`) stay in pxekit
  and gain a pointer to the matching `tftp.hostile.*` row here; this repository proves the TFTP part.

## What is deliberately not built

- **No sockets, no async, no threads.** A `UdpSocket` loop is thirty lines in the caller and is `pxeserve`'s.
- **No write transfers (WRQ).** The codec decodes a write request so that the server can refuse it with a stated error
  (`tftp.wrq-refused`); no write state machine, no file creation, and the client does not upload. If an upload is ever
  wanted it is a new row and a new decision, not a flag.
- **No multicast.** RFC 2090 (TFTP Multicast Option) is Experimental, and UEFI's MTFTP chapters are not built either
  (`pxekit/PLAN.md` says the same).
- **No netascii or mail conversion in v1**, pending owner decision D1: today the server refuses both modes with a stated
  error and serves octet only. RFC 1350 section 5 says a host that receives netascii data must translate it, so this is a
  conscious non-conformance for a boot server, recorded as such, not an omission.
- **No TFTP URI parsing.** RFC 3617 defines a URI scheme; a caller that has a `tftp:` URI parses it with a URI library.
- **No TLS, DTLS, authentication or access control inside the protocol.** TFTP has none (RFC 3617 section 5 says so and
  calls its use strongly discouraged outside the most limited circumstances); the sandbox and the caller's bind address
  are the only controls, and the README must say so.
- **No file-system policy beyond the sandbox**: no directory listings, no per-client roots, no virtual hosts, no
  generated content.
- **No vendor quirk shims in the core.** A behaviour a specific firmware needs is a row with a fixture and a named policy
  switch, never a silent special case (`tftp.firmware-quirks` stays in pxekit until a fixture exists).

## Layering

One workspace, one crate to start (`crates/tftpkit`, already scaffolded). Modules, in the order they depend on each other:

| Module | Holds | Depends on |
|---|---|---|
| `packet` | opcodes, `Packet`, `Request`, `Options`, `ErrorCode`, `Mode`, `DecodeError`, `EncodeError` | nothing |
| `options` | option names, value ranges, negotiation | `packet` |
| `block` | 64-bit logical block numbers, wire mapping, `Rollover` | nothing |
| `config` | `ServerConfig`, `ClientConfig` and their limits | `options`, `block` |
| `provider` | `FileProvider`, `FileReader`, `FileError`, `MemoryFiles` | nothing |
| `sandbox` | lexical `validate_name`, `SandboxError` | nothing |
| `server`, `client` | the state machines | all of the above |
| `fs` (feature `dirfs`) | `DirFiles`, `LinkPolicy`, `resolve_under` | `sandbox`, `provider`, `std` |

`docs/layout.md` (from the scaffold) says to keep `lib.rs` to module declarations and re-exports; the module names above
are those of `pxekit-tftp` so that the move is a copy and not a redesign. A split into several crates is not planned: the
codec alone has no consumer yet that would pay for the extra manifest.

## Hostile input

A TFTP server is reachable by every host on its segment, and the file name, the options and the block numbers are all
theirs. Every parse of bytes from a peer returns an error or a shorter reading, never panics, never sizes an allocation
from an unchecked field, and the reply to a *refused or malformed* request is one small ERROR (`tftp.hostile.truncate`, `.fuzz`, `.amplify`). An *accepted* read is answered with data, about 50 times a 10-octet request for the first block, which is inherent in TFTP; the control for that is the caller's per-source rate and concurrency limits, not this crate. The file
name goes through the sandbox before any file is opened (`tftp.sandbox.lexical`). Residual risk that the code of
`pxekit-tftp` already records and that moves with it: a swap between the sandbox check and `open` (the served root must
not be writable by untrusted users), and symlink tests that skip themselves on Windows without privilege.

## Dependencies: first-party only

Owner direction (2026-12-05): libraries are first-party. The core keeps zero dependencies (`tftp.noio`). If a need
appears (a URI parser, packet-capture fixtures, a socket driver in a caller), the answer is a workspace sibling project
(for example the ones other sessions are building) or code written here, never a third-party crate by default. A
third-party dev-dependency or a proposal for one is an owner decision, stated in the commit message as `AGENTS.md`
requires. Consequence for D4 in `ROADMAP.md`: the pxekit to tftpkit link and any later link to a sibling kit are
first-party links between repositories, so the path, git or registry choice there is one policy for all of them.

## Name

`tftpkit` is not yet checked for crates.io, PyPI or trademarks; the scaffold's manifest carries `publish = false` with the
command that checks it (`python names.py --crates tftpkit`). That stays until the check is run by the owner (D4).

## Ladder

M0 plan, sources, RFC map, roadmap, migration plan (this change). M1 the move: copy `pxekit-tftp` here, with its tests,
once `docs/migration.md` step 1 is met, and close the rows it already proves. M2 the rows `pxekit-tftp` does not prove
yet (`tftp.netascii` if D1 says convert, `tftp.hostile.amplify`, the errata and RFC-vector rows' anchors). M3 pxekit
switches its dependency and deletes the old crate. M4 publication, if D4 says so.
