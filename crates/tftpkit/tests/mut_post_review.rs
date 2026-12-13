//! Boundaries of the post-review changes (dally re-acknowledgement, provider error text,
//! `DirFiles::with_max_name_len`, the rewritten `timeout` check). Found by mutation of the lines changed after the first sweep.

mod common;

use std::fs;
use std::path::PathBuf;

use common::addr;
use tftpkit::fs::DirFiles;
use tftpkit::options::negotiate_read;
use tftpkit::sandbox::LinkPolicy;
use tftpkit::{
    ClientAction, ClientConfig, ClientEvent, ClientSession, FileError, FileProvider, Mode, Options,
    Outcome, Packet, Request, ServerAction, ServerConfig, ServerEvent, ServerSession,
};

/// Each retransmitted final block is re-acknowledged to the locked peer, exactly
/// `max_retries` times; the next one ends the session and sends nothing.
#[test]
fn dally_reacknowledges_the_peer_exactly_max_retries_times() {
    let tid = addr("10.0.0.1:2000");
    let mut cfg = ClientConfig::new("f");
    cfg.max_retries = 3;
    let (mut c, _) = ClientSession::start(cfg, addr("10.0.0.1:69"));
    let last_block = || ClientEvent::Packet {
        from: tid,
        packet: Packet::Data {
            block: 1,
            data: b"abc".to_vec(),
        },
    };
    let _ = c.handle(last_block());
    for i in 0..3 {
        assert_eq!(
            c.handle(last_block()),
            [ClientAction::Send {
                to: tid,
                packet: Packet::Ack { block: 1 },
            }],
            "round {i}"
        );
    }
    assert_eq!(
        c.handle(last_block()),
        [ClientAction::Finish(Outcome::Completed)]
    );
}

fn sent_message(provider_text: &str) -> String {
    let rrq = Packet::Rrq(Request {
        filename: "f".into(),
        mode: Mode::Octet,
        options: Options::new(),
    });
    let (mut s, _) = ServerSession::start(ServerConfig::default(), addr("10.0.0.2:4000"), rrq);
    let acts = s.handle(ServerEvent::FileFailed(FileError::Other(
        provider_text.to_string(),
    )));
    acts.iter()
        .find_map(|a| match a {
            ServerAction::Send {
                packet: Packet::Error { message, .. },
                ..
            } => Some(message.clone()),
            _ => None,
        })
        .expect("an ERROR")
}

/// The provider text is kept up to exactly 64 octets, cut at the first character that does
/// not fit, with every control character (not only NUL) removed.
#[test]
fn provider_error_text_is_cut_at_64_octets_without_control_characters() {
    assert_eq!(sent_message("a\r\n\t\0b\x7f"), "ab");
    assert_eq!(sent_message(&"x".repeat(70)), "x".repeat(64));
    assert_eq!(sent_message(&"é".repeat(40)), "é".repeat(32));
    // the two-octet character does not fit after 63 octets, and nothing after it is kept
    let text = format!("{}éy", "x".repeat(63));
    assert_eq!(sent_message(&text), "x".repeat(63));
}

/// A `timeout` below the server's minimum is omitted from the OACK, not granted.
#[test]
fn timeout_below_the_server_minimum_is_not_granted() {
    let cfg = ServerConfig {
        min_timeout_secs: 5,
        ..ServerConfig::default()
    };
    for (asked, granted) in [("4", None), ("5", Some("5"))] {
        let mut req = Options::new();
        req.push("timeout", asked);
        assert_eq!(negotiate_read(&cfg, &req, 0).oack.get("timeout"), granted);
    }
}

struct Root(PathBuf);

impl Root {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("tftpkit-{tag}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn files(&self) -> DirFiles {
        DirFiles::new(&self.0, LinkPolicy::Refuse).unwrap()
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn refusal(files: &DirFiles, name: &str) -> FileError {
    files.open(name).map(|_| ()).expect_err("must not open")
}

/// The name limit is 255 octets unless changed, and `with_max_name_len` moves it exactly.
#[test]
fn name_length_limit_is_exact() {
    let root = Root::new("namelen");
    let files = root.files();
    assert_eq!(refusal(&files, &"a".repeat(255)), FileError::NotFound);
    assert_eq!(refusal(&files, &"a".repeat(256)), FileError::AccessDenied);

    let short = root.files().with_max_name_len(5);
    assert_eq!(refusal(&short, "abcde"), FileError::NotFound);
    assert_eq!(refusal(&short, "abcdef"), FileError::AccessDenied);
}

/// An I/O failure other than not-found is reported as an I/O error, not as an access
/// violation. A component longer than the file system allows gets there on Windows and Linux
/// once the name limit is raised past 255.
#[test]
fn an_io_failure_while_resolving_is_not_an_access_violation() {
    let root = Root::new("io");
    let files = root.files().with_max_name_len(1000);
    assert_eq!(
        refusal(&files, &"a".repeat(256)),
        FileError::Other("i/o error".into())
    );
}
