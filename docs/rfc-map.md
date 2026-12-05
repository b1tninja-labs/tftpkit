# Where every RFC claim in this repository comes from

Every row was read through the `primarysource` `rfc_*` tools (`rfc_info`, `rfc_outline`, `rfc_read`, `rfc_grep`,
`rfc_search`, `rfc_errata`) on 2026-12-05. No number, section, range, error code or status here is from memory. Sources
outside the RFC series are in [sources.md](sources.md). "Errata" counts are as the tool reported them.

RFC 2347, 2348 and 2349 have **no numbered sections** in the tool: the body of each sits under "Abstract" with unnumbered
headings, and paragraphs are addressed as `#section-u.abstract-N`. Rows cite them by heading name and that paragraph
number. RFC 1350, 7440, 1123 and 3617 are numbered.

## The spine

| Document | Title | Status | Published | Errata (at reading) | Used for |
|---|---|---|---|---|---|
| RFC 1350 (STD 33) | The TFTP Protocol (Revision 2) | Internet Standard, current; obsoletes RFC 783; updated by RFC 1782, 1783, 1784, 1785, 2347, 2348, 2349 | 1992-07 | 2 verified (4971 editorial, 7167 technical, both section 6), 1 held for document update (1712, editorial, section 3, a spelling of "Acknowledgements") | packets (5), transfer identifiers (4), normal and premature termination (6, 7), error codes 0 to 7 (Appendix I) |
| RFC 2347 | TFTP Option Extension | Draft Standard, current; obsoletes RFC 1782; updates RFC 1350 | 1998-05 | 1 verified (1258, technical, "Examples": the write example is labelled RRQ, should be WRQ) | option append and OACK (opcode 6), error 8, request size, negotiation rules |
| RFC 2348 | TFTP Blocksize Option | Draft Standard, current; obsoletes RFC 1783; updates RFC 1350 | 1998-05 | none | `blksize` |
| RFC 2349 | TFTP Timeout Interval and Transfer Size Options | Draft Standard, current; obsoletes RFC 1784; updates RFC 1350 | 1998-05 | none | `timeout`, `tsize` |
| RFC 7440 | TFTP Windowsize Option | Proposed Standard, current | 2015-01 | none | `windowsize`; traffic flow and error handling (4); congestion and error control (6) |
| RFC 1123 (STD 3) | Requirements for Internet Hosts - Application and Support | Internet Standard, current; updated by RFC 1349, 2181, 5321, 5966, 7766, 9210 | 1989-10 | 8 verified, none on 4.2.3.1 | the Sorcerer's Apprentice fix (4.2.3.1) |
| RFC 3617 | URI Scheme and Applicability Statement for TFTP | Informational, current (Independent stream) | 2003-10 | none | security and applicability statement (5); the URI scheme is not built |
| RFC 1785 | TFTP Option Negotiation Analysis | Informational, current; updates RFC 1350 | 1995-03 | none | context: options in a request do not cause pathological behaviour on servers without option support; not cited by a row |
| RFC 2090 | TFTP Multicast Option | **Experimental**, current | 1997-02 | none | **not implemented**; recorded so nobody reads it as part of the option set |
| RFC 8085 (BCP 145) | UDP Usage Guidelines | Best Current Practice, current; obsoletes RFC 5405; updated by RFC 8899 | 2017-03 | 1 verified | the successor of RFC 5405, which RFC 7440 6 cites. Its section 3.1 is "Congestion Control Guidelines" and so is RFC 5405's section 3.1 that RFC 7440 6 names (both headings confirmed with `rfc_outline` on 2026-12-05; the bodies of the two sections were not read, so "same guidance" is not claimed) |
| RFC 768 (STD 6) | User Datagram Protocol | Internet Standard, current; updated by RFC 9868 | 1980-08 | none | transport; context only |
| BCP 14 | RFC 2119 and RFC 8174 | Best Current Practice, current | 1997 and 2017 | 8 verified (as the alias reports) | wording convention for MUST and SHOULD in the rows |
| RFC 1782 | TFTP Option Extension | Proposed Standard, **OBSOLETE**, obsoleted by RFC 2347 | 1995-03 | none | **do not cite** |
| RFC 783 | TFTP Protocol (revision 2) | status unknown in the tool, **OBSOLETE**, obsoleted by RFC 1350 | 1981-06 | 2 verified | **do not cite** (RFC 1123 4.2.1 still names it as TFTP's definition; RFC 1350 is the current text) |
| RFC 5405 | Unicast UDP Usage Guidelines for Application Designers | BCP, **OBSOLETE**, obsoleted by RFC 8085 | 2008-11 | none | **do not cite**; RFC 7440 6 does, and says "Section 3.1 of [RFC5405]" |

## Facts rows rely on, with where each was read

Each line is a claim a row makes, the ref that carries it, and whether the wording was read or only the heading.

| Claim | Ref (primarysource) | Read |
|---|---|---|
| Opcodes 1 to 5: RRQ, WRQ, DATA, ACK, ERROR; block numbers begin at 1; data 0 to 512 bytes, fewer than 512 ends the transfer; mode strings are matched in any case; octet mode; mail mode must begin with a WRQ | RFC 1350 5 paragraphs 2, 6, 11 | read |
| ACK echoes the DATA block number; an ERROR packet can be the acknowledgment of any packet; the error message is netascii and NUL-terminated | RFC 1350 5 paragraphs 15, 18 | read |
| Error codes 0 to 7: not defined, file not found, access violation, disk full or allocation exceeded, illegal TFTP operation, unknown transfer ID, file already exists, no such user | RFC 1350 Appendix I paragraph 11 (by `rfc_grep`) | read |
| Requests go to port 69 decimal; each end chooses a TID, randomly; a packet whose source TID does not match is discarded, an error is sent to its source, and the transfer is not disturbed | RFC 1350 4 paragraphs 2, 6, 7 | read |
| A new error code, 8, ends a transfer because of option negotiation; the OACK is opcode 6; a request is at most 512 octets; an option may be specified only once; option order is not significant | RFC 2347 "Packet Formats" paragraphs 6, 16, 19; "Negotiation Protocol" paragraph 24 | read |
| The server must not include an option the client did not request; unsupported options should be omitted, not cause an ERROR; an unacknowledged option is treated as never requested | RFC 2347 "Negotiation Protocol" paragraphs 25, 26 | read |
| For a read, the client confirms with ACK 0 and rejects with ERROR 8; an OACK with an unrequested option should be answered with ERROR 8 | RFC 2347 "Negotiation Protocol" paragraphs 36, 37 | read |
| `blksize` 8 to 65464 octets (data only, not the four header octets); the OACK value must be at most the requested one; the client uses it or sends ERROR 8; an exact multiple of the block size ends with an empty DATA | RFC 2348 "Blocksize Option Specification" paragraphs 10, 14, 15 | read |
| `timeout` 1 to 255 seconds; the OACK value must match the request | RFC 2349 "Timeout Interval Option Specification" paragraphs 10, 14 | read |
| `tsize`: in a read request the size is 0 and the OACK carries the file size in octets; the client may abort with error 3; in a write request the size is given and echoed | RFC 2349 "Transfer Size Option Specification" paragraph 26 | read |
| `windowsize` 1 to 65535 blocks, option name case-insensitive; the OACK value MUST be at most the requested one; the client uses it or sends ERROR 8; a window shorter than the negotiated one is the final window | RFC 7440 3 paragraphs 6, 7, 11, 13 | read |
| The sender MUST send the window of consecutive blocks then wait; the receiver MUST ACK the last block of the window; on timeout the last received ACK sets the start of the next window; on a sequence error the receiver SHOULD ACK the last block received correctly, and the sender SHOULD send a new window whose beginning MUST be set based on the ACK received out of sequence; windowsize 1 MUST equal RFC 1350 traffic | RFC 7440 4 paragraphs 2 to 5 | read |
| Implementations SHOULD set a maximum number of retries and abort after it; the example is windowsize 8, blksize 1456, 6 retries, 1 s timeout, 80 microseconds minimum inter-packet delay | RFC 7440 6 paragraphs 2 to 4 | read |
| The sender must never resend the current DATA on receipt of a duplicate ACK ("MUST contain the fix") | RFC 1123 4.2.3.1 paragraph 2 | read |
| TFTP has no access control inside the protocol and no protection against a man in the middle; implementations should check the bounds of transfers; its use is strongly discouraged except where memory and CPU are at the highest premium | RFC 3617 5 paragraphs 2, 6 | read |
| RFC 2349 says the basic protocol has no security mechanism and the extensions add no additional risk | RFC 2349 "Security Considerations" | read |
| A server SHOULD include configurable access control over what pathnames are allowed | RFC 1123 4.2.3.4 paragraph 1 | read |
| netascii is ASCII with the Telnet modifications, 8 bit; mail mode "is obsolete and should not be implemented or used". The ASCII standard named in reference [1] is "USASI X3.4-1968" | RFC 1350 1 paragraph 3; reference [1] (`rfc_grep`, `#section-u.references-1`) | read |
| An ERROR packet (opcode 5) is sent when a request cannot be granted or an error occurs during the transfer; "This is only a courtesy since it will not be retransmitted or acknowledged, so it may never be received"; timeouts must also be used to detect errors (the basis of the pxekit sweep's statement that an ERROR is neither acknowledged nor retransmitted, so a peer never needs to answer one) | RFC 1350 7 paragraph 1 | read |
| Option negotiation: "an option may only be specified once" and "The order of the options is not significant" (the client appends the options to the RRQ or WRQ) | RFC 2347 "Negotiation Protocol" paragraph 24 | read |
| Nothing in RFC 1350 or RFC 7440 addresses a block number past 65535 | `rfc_grep` of RFC 1350, 2347, 2348, 2349 and 7440 for 65535, 65536, roll, wrap, overflow, largest, maximum (RFC 1350, 2348, 2349: no match; RFC 2347: only "maximum size of a request packet"; RFC 7440: the windowsize range, the retry cap and example, and a false hit on "roll" inside "controlling" in section 7 paragraph 2); `rfc_search` for the topic returned no passage that does | grep and search; RFC 2347 to 2349 also read in full on 2026-12-05 (they are short) |

## Errata that matter

| Document | Erratum | Section | Effect on this repository |
|---|---|---|---|
| RFC 1350 | 4971, verified, editorial | 6 | Changes "Datagram length < 516" to "< 512". Disagrees with 7167. |
| RFC 1350 | 7167, verified, technical | 6 | Changes the same text to "< 524", on the argument, in its note, that "Datagram" means the UDP datagram (the note was read only in part; how 524 is derived is not claimed here). The two errata contradict each other and the printed 516. `tftp.errata` ends a transfer on a DATA with fewer data bytes than the block size and never on a datagram length |
| RFC 1350 | 1712, held for document update, editorial | 3 | Changes the spelling "Acknowlegements" to "Acknowledgements" (read with `rfc_errata`, status all, 2026-12-05); no effect on behaviour |
| RFC 1123 | 9207, **reported (unverified)**, section 4.2.3.1 | 4.2.3.1 | Says the example's "ACK X+3" (steps 10 and 12) should echo X+2, since an ACK carries the block number of the DATA it acknowledges. Read with `rfc_errata` on 2026-12-05; status Reported, not Verified, so not relied on: the fix itself (paragraph 2) is unaffected |
| RFC 2347 | 1258, verified, technical | Examples | The write example is printed with RRQ where it should say WRQ. A test vector built from the example must use opcode 2 |

## Not in the RFC series, and not read

- The IANA registry of TFTP option names and values was not looked up. The option set here is the five options in RFC
  2347 to 2349 and RFC 7440; whether others are registered is **not claimed**.
- Behaviour of real boot ROMs and firmware TFTP clients (block sizes asked, retransmit timing, `tsize` probes) is in no
  RFC. It is evidence for pxekit's `tftp.firmware-quirks` row and for a captured fixture, not for this file.
- The body of RFC 8085 section 3.1 (and of RFC 5405 section 3.1) was not read, only its heading (see the table); the
  congestion-control wording of RFC 7440 6 is cited as RFC 7440's, with the obsolete reference noted.
- Other TFTP implementations (tftp-hpa, dnsmasq and so on) were not read; no interoperability claim is made from them.
