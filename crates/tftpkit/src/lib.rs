//! Sans-I/O TFTP for network booting.
//!
//! No sockets, clocks, threads or dependencies: a session is fed events (a packet, the result
//! of opening or reading a file, a timer firing) and returns actions for the caller to carry
//! out. The caller owns UDP, port 69, a fresh random port per request, and the timers.
//!
//! ```
//! use tftpkit::{
//!     Mode, Options, Packet, Request, ServerAction, ServerConfig, ServerEvent, ServerSession,
//! };
//!
//! let peer = "192.0.2.1:4000".parse().unwrap();
//! let rrq = Packet::Rrq(Request {
//!     filename: "boot/x".into(),
//!     mode: Mode::Octet,
//!     options: Options::new(),
//! });
//! // The first datagram from a client starts a session; it asks the caller to open the file.
//! let (mut session, actions) = ServerSession::start(ServerConfig::default(), peer, rrq);
//! assert!(matches!(&actions[0], ServerAction::Open { name } if name == "boot/x"));
//!
//! // The caller opens it and reports the size, then reads what the session asks for.
//! let actions = session.handle(ServerEvent::FileOpened { size: 3 });
//! assert!(actions.iter().any(|a| matches!(a, ServerAction::Read { offset: 0, .. })));
//! let actions = session.handle(ServerEvent::ReadDone(b"abc".to_vec()));
//! assert!(actions.iter().any(|a| matches!(
//!     a,
//!     ServerAction::Send { packet: Packet::Data { block: 1, .. }, .. }
//! )));
//! ```
//!
//! See the README for the RFC map, behaviours and unverified items. The file-system provider
//! (`fs::DirFiles`) is behind the `dirfs` feature; the core has no dependencies.

pub mod block;
pub mod client;
pub mod config;
#[cfg(feature = "dirfs")]
pub mod fs;
pub mod options;
pub mod packet;
pub mod provider;
pub mod sandbox;
pub mod server;

pub use block::Rollover;
pub use client::{ClientAction, ClientEvent, ClientSession};
pub use config::{ClientConfig, ServerConfig};
pub use packet::{DecodeError, EncodeError, ErrorCode, Mode, Options, Packet, Request};
pub use provider::{FileError, FileProvider, FileReader, MemoryFiles};
pub use server::{Outcome, ServerAction, ServerEvent, ServerSession};
