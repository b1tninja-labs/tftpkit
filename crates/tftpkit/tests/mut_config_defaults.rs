//! The documented defaults are part of the contract: nothing else pins them, so a changed
//! literal in `ServerConfig::default` or `ClientConfig::new` passed every other test.

use std::time::Duration;

use tftpkit::{ClientConfig, Rollover, ServerConfig};

#[test]
fn server_defaults_are_the_documented_ones() {
    let c = ServerConfig::default();
    assert_eq!(c.max_blksize, 1456);
    assert_eq!(c.max_windowsize, 8);
    assert_eq!(c.max_window_bytes, 1 << 20);
    assert_eq!(c.max_retries, 6, "RFC 7440 section 6 example: 6 attempts");
    assert_eq!(c.default_timeout, Duration::from_secs(1));
    assert_eq!(c.min_timeout_secs, 1);
    assert_eq!(c.max_timeout_secs, 60);
    assert_eq!(c.max_file_size, 1 << 32);
    assert_eq!(c.rollover, Rollover::Wrap);
    assert_eq!(c.max_name_len, 255);
}

#[test]
fn client_defaults_are_the_documented_ones() {
    let c = ClientConfig::new("f");
    assert_eq!(c.filename, "f");
    assert_eq!(
        (c.blksize, c.windowsize, c.timeout_secs),
        (None, None, None)
    );
    assert!(!c.request_tsize);
    assert_eq!(c.timeout, Duration::from_secs(1));
    assert_eq!(c.max_retries, 6);
    assert_eq!(c.max_file_size, 1 << 32);
    assert_eq!(c.rollover, Rollover::Wrap);
}
