# Portfolio position

This file has the shape `projecthub shells generate` gives generated projects, written by hand because `tftpkit` is **not
yet registered** in `D:\code\PORTFOLIO.md`, which this change does not edit. When it is registered, regenerate this file
from the portfolio plan and discard this one. Two documents govern this project and they govern different things: the
obligation table in [../ROADMAP.md](../ROADMAP.md) governs protocol work, and this file governs sequencing: which wave
the project sits in, what has to exist before it can ship behaviour, and what must not be started while it is
unfinished. `PORTFOLIO.md` at the workspace root is the authority on both.

## Position

**Tier: not assigned. Wave: not assigned.** The practical position is that of a library split out of `pxekit`, whose
lab server `pxeserve` is its first consumer. It is scaffolded by `projecthub` (a Rust workspace, one crate, `name()` only)
and holds no protocol code until the move.

## Depends on

- **No other project in the workspace.** The core has no dependencies at all (`tftp.noio`).
- **`pxekit`'s end-to-end stack passing** (`docs/migration.md` step 1). This is a sequencing dependency on source
  code, not a build dependency: the code to be moved is `pxekit-tftp`, other agents are still editing it, and moving it
  early forks it. Until step 1 is met no code is written here.
- **Owner decisions D1 to D5** in `ROADMAP.md`; D1 (netascii) and D2 (rollover) change what is built, D3 to D5 change how
  the move is done.

## Consumed by

- **pxekit** (`pxeserve`, and through it `hyperward`'s network-boot tests) - after the move, as its TFTP dependency.
- Any future project that needs a TFTP server or client state machine without a socket library. None is named.

## Sequencing rules

- At most two projects in the portfolio carry real effort at once; check `PORTFOLIO.md` before starting M1.
- Do not start M1 (the copy) before `docs/migration.md` step 1 holds: a second copy of moving code is two bugs.
- Never leave two copies of the code in different repositories after M3 (`mig.remove`).
- No row closes on a claim about `pxekit-tftp` read from its README; it closes on a test that passes here and was shown to
  fail when the behaviour was broken once.

Protocol facts come from `docs/rfc-map.md` and the RFC Editor record, never from memory. This file positions the work; it
is not a source for anything a row cites.
