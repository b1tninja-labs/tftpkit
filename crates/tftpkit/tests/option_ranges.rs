//! Numeric ranges of the negotiated options, checked at their boundaries with a server
//! configured loosely enough that policy limits do not hide the protocol limits.
//! RFC 2348: blksize 8..=65464; RFC 2349: timeout 1..=255; RFC 7440 section 3: windowsize 1..=65535.

use tftpkit::ServerConfig;
use tftpkit::options::negotiate_read;
use tftpkit::packet::Options;

fn loose() -> ServerConfig {
    ServerConfig {
        max_blksize: u16::MAX,
        max_windowsize: u16::MAX,
        max_window_bytes: usize::MAX,
        min_timeout_secs: 1,
        max_timeout_secs: 255,
        ..ServerConfig::default()
    }
}

fn answered(name: &str, value: &str) -> Option<String> {
    let mut req = Options::new();
    req.push(name, value);
    let n = negotiate_read(&loose(), &req, 0);
    n.oack.get(name).map(str::to_string)
}

#[test]
fn blksize_range_is_8_to_65464() {
    assert_eq!(answered("blksize", "7"), None);
    assert_eq!(answered("blksize", "8").as_deref(), Some("8"));
    assert_eq!(answered("blksize", "65464").as_deref(), Some("65464"));
    // above the RFC maximum the answer is the smaller value, never the larger request
    assert_eq!(answered("blksize", "65465").as_deref(), Some("65464"));
    assert_eq!(answered("blksize", "65535").as_deref(), Some("65464"));
}

#[test]
fn timeout_range_is_1_to_255() {
    assert_eq!(answered("timeout", "0"), None);
    assert_eq!(answered("timeout", "1").as_deref(), Some("1"));
    assert_eq!(answered("timeout", "255").as_deref(), Some("255"));
    assert_eq!(answered("timeout", "256"), None);
}

#[test]
fn windowsize_range_is_1_to_65535() {
    assert_eq!(answered("windowsize", "0"), None);
    assert_eq!(answered("windowsize", "1").as_deref(), Some("1"));
    assert_eq!(answered("windowsize", "65535").as_deref(), Some("65535"));
    // above the RFC maximum the answer is the smaller value, never the larger request
    assert_eq!(answered("windowsize", "65536").as_deref(), Some("65535"));
}
