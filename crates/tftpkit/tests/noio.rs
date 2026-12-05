//! Evidence that the default feature set stays free of I/O, clocks, threads and randomness.
//! The check reads the crate's own sources, so a stray `std::net` fails the test run.

use std::fs;
use std::path::{Path, PathBuf};

/// Tokens the sans-I/O core must never mention.
const FORBIDDEN: &[&str] = &[
    // `std::net::SocketAddr` is a plain value type and is used; sockets and resolvers are not.
    "UdpSocket",
    "TcpStream",
    "TcpListener",
    "ToSocketAddrs",
    "std::thread",
    "std::time::Instant",
    "std::time::SystemTime",
    "Instant::now",
    "SystemTime::now",
    "std::fs",
    "std::process",
    "std::env",
    "rand::",
    "getrandom",
];

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            sources(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn core_sources_touch_no_io_clock_thread_or_randomness() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    sources(&src, &mut files);
    assert!(files.len() >= 10, "found only {files:?}");
    let mut hits = Vec::new();
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        // fs.rs is the whole `dirfs` feature; sandbox.rs keeps `std::fs` in `dirfs`-gated items
        if name == "fs.rs" {
            continue;
        }
        for (n, line) in fs::read_to_string(&f).unwrap().lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            for t in FORBIDDEN {
                if code.contains(t) && !(name == "sandbox.rs" && *t == "std::fs") {
                    hits.push(format!("{name}:{}: {t}", n + 1));
                }
            }
        }
    }
    assert!(hits.is_empty(), "{hits:#?}");
}
