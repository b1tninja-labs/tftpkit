//! `is_error_datagram` decides whether a malformed datagram may be answered at all. The
//! shortest datagram that is an ERROR by opcode is exactly two octets.

use tftpkit::packet::is_error_datagram;

#[test]
fn a_bare_error_opcode_is_an_error_datagram() {
    assert!(is_error_datagram(&[0, 5]), "two octets are enough");
    assert!(is_error_datagram(&[0, 5, 0, 1]));
    assert!(!is_error_datagram(&[0, 4]));
    assert!(!is_error_datagram(&[5]), "one octet is not an opcode");
    assert!(!is_error_datagram(&[]));
}
