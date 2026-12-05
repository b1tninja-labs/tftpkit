# Changelog

## 0.1.0

First release. Moved from `pxekit-tftp`.

- Codec for RRQ, WRQ, DATA, ACK, ERROR and OACK (RFC 1350, RFC 2347) with the `blksize`, `tsize`, `timeout` and
  `windowsize` options (RFC 2348, RFC 2349, RFC 7440).
- Server read-transfer and client receive state machines, windowed, with retries and block-number rollover policy.
- Read-only server: write requests are refused; netascii and mail are refused (octet only).
- File-name sandbox, and `DirFiles` behind the `dirfs` feature (off by default).
- `ServerEvent::Malformed` and `ClientEvent::Malformed` carry `was_error`; an ERROR is never answered with an ERROR.
- No dependencies, no `unsafe`.
- No reply to a broadcast, multicast or unspecified source or to port 0; each option answered once; a negotiated `blksize` is capped to `max_window_bytes`; the reply to a malformed datagram is a fixed 15-octet ERROR.
- Review fixes: IPv4-mapped IPv6 broadcast, multicast and unspecified sources are refused; provider error text is bounded and control characters are dropped; a client that has finished a transfer ignores damaged datagrams and ends the dally after `max_retries` re-ACKs; windows above 32767 blocks are not granted or requested (`MAX_SAFE_WINDOWSIZE`); `DirFiles::with_max_name_len`.
