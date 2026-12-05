//! Sans-I/O TFTP for network booting.
//!
//! See the crate README for the RFC map, behaviours and unverified items. The file-system
//! provider (`fs::DirFiles`) is behind the `dirfs` feature; the core has no dependencies.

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
