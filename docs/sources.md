# tftpkit sources: the specification spine

Written 2026-12-05 (M0). **In primarysource** means a tool of the `primarysource` MCP server serves it with a ref (the RFC
series: `rfc_*`). **On disk** means the file is in a sibling repository and was read there. **Not read** means named so
that nobody assumes it was. Nothing here quotes a specification at length; rows in `ROADMAP.md` cite refs and the paragraphs
read are listed in `docs/rfc-map.md`.

## How the catalog was reached

- primarysource tool group used: `rfc_*` (info, outline, read, grep, search, errata). `rfc_info` gave status and
  successor for every RFC named in `docs/rfc-map.md`; the obsolete ones found (RFC 783, RFC 1782, RFC 5405) are marked
  there. The `itu`, `nist`, `usb`, `bluetooth`, `iso`, `gm`, `sae`, `fido`, `w3c` and `openspecs` groups were not searched:
  TFTP is an IETF protocol and none of them is where it lives.
- `mirc` (another MCP server in this session) failed to connect and is irrelevant to TFTP.

## RFCs

All in primarysource. The set is the five that define the wire protocol and options (RFC 1350, 2347, 2348, 2349, 7440),
RFC 1123 for the one host-requirements rule that changes sender behaviour, and RFC 3617 for the applicability and security
statement. Status, successor and errata: `docs/rfc-map.md`.

| Source | Used for | State |
|---|---|---|
| RFC 1350, 2347, 2348, 2349, 7440 | every `tftp.*` protocol row | In primarysource, current; parts read are listed in `docs/rfc-map.md` (2347, 2348 and 2349 read in full on 2026-12-05) |
| RFC 1123 4.2.3.1 | `tftp.sorcerer` | In primarysource, read |
| RFC 3617 5 | `PLAN.md` security stance, `tftp.limits.memory` | In primarysource, read; Informational |
| RFC 2090 (multicast option) | none | In primarysource, **Experimental**; not built |
| RFC 8085 | none yet | In primarysource, current (obsoletes RFC 5405); only the heading of section 3.1 was read, not its body |

## Code and documents in sibling repositories

| Source | Used for | State |
|---|---|---|
| `D:\code\pxekit\crates\pxekit-tftp` (sources `block.rs`, `client.rs`, `config.rs`, `fs.rs`, `lib.rs`, `options.rs`, `packet.rs`, `provider.rs`, `sandbox.rs`, `server.rs`; tests `client_behaviour.rs`, `codec_fuzz.rs`, `rfc_vectors.rs`, `sandbox_sweep.rs`, `server_behaviour.rs`, `transfer_sim.rs`, `common/`; 4,394 lines in all by `wc -l` at 2026-12-05) | the code that moves in M1 | On disk. Read: `README.md`, `Cargo.toml`, `lib.rs` (public re-exports), the head of `sandbox.rs`, the public items of `provider.rs` and `fs.rs`. **Not read**: the bodies of the state machines and the tests. Other agents are still editing it; re-measure at the freeze commit (`docs/migration.md` step 2) |
| `D:\code\pxekit\PLAN.md`, `ROADMAP.md` (the `tftp.*`, `boot.hostile.*`, `srv.*` rows and decisions D1 to D8), `docs/rfc-map.md`, `docs/plan.md`, `docs/sources.md` | scope, grammar, what stays in pxekit | On disk, read 2026-12-05. The `tftp.*` rows there are `[open]` stubs although the crate exists; that drift is why `ROADMAP.md` here says rows close only on a test that passes in this repository |
| `D:\code\pxekit\crates\pxeserve\Cargo.toml` | the only consumer of `pxekit-tftp` found by a search of `pxekit` for `pxekit_tftp` and `pxekit-tftp` | On disk, searched 2026-12-05 by pattern over `crates/pxeserve` and `crates/pxekit` (`pxekit-dhcp` and a possible `pxekit-http` were not searched; the latter did not exist); a consumer added since is not excluded |

## Not found, not read

- **Real client behaviour.** No capture of a Hyper-V or other firmware TFTP client is in this repository; pxekit's rows
  `hv.fixtures` and `tftp.firmware-quirks` hold that need, and owner decision D7 there (captures) is what unblocks it.
- **The IANA TFTP option registry.** Not looked up (`docs/rfc-map.md`, last section).
- **Other TFTP implementations** (tftp-hpa, dnsmasq, atftp, Windows TFTP): not read, no interoperability claim.
- **RFC 8085 section 3.1**: the obsolete RFC 5405 reference in RFC 7440 6 resolves by heading only (both are "Congestion
  Control Guidelines"); the bodies were not compared.
- **Rust references** (the edition guide, the clippy lint list): the scaffold's `docs/msrv.md` carries those decisions;
  nothing here depends on them.

## Unverified

- Every statement of what `pxekit-tftp` does comes from its README (`Behaviours`, `Unverified or chosen without an RFC`)
  and has not been checked against the code or by running its tests. In particular the README lists policy choices of its
  own (clamping a block size to the server maximum, omitting invalid option values, error 4 for netascii and mail, error 2
  for a write request, error 3 for a size cap, one duplicate ACK per gap) and says they were not checked against real boot
  ROMs; they move as that crate's policy and are labelled policy in the rows.
- The name `tftpkit` was not checked on crates.io, PyPI or for trademarks (`ROADMAP.md` `pub.name`).
