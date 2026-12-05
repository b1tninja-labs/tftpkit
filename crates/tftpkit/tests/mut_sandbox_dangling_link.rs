//! With `LinkPolicy::WithinRoot` a link is followed, so a dangling one is reached by
//! `canonicalize`, whose not-found error must come out as `NotFound` (-> ERROR 1) and not as `Io`
//! (-> ERROR 0). Found by mutation: the two arms of that mapping could be swapped unnoticed.

use std::fs;
use std::path::{Path, PathBuf};

use tftpkit::sandbox::{LinkPolicy, SandboxError, resolve_under};

struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[cfg(windows)]
fn junction(target: &Path, link: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|o| o.status.success())
}

/// A link to `target`, which exists at the time of the call. Windows: a junction (no privilege
/// needed), else a symlink where the platform allows one.
fn try_link(target: &Path, link: &Path) -> bool {
    #[cfg(windows)]
    {
        junction(target, link) || std::os::windows::fs::symlink_dir(target, link).is_ok()
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

#[test]
fn a_dangling_link_under_within_root_is_not_found() {
    let t = Tmp(std::env::temp_dir().join(format!("tftpkit-mut-dangling-{}", std::process::id())));
    let _ = fs::remove_dir_all(&t.0);
    fs::create_dir_all(&t.0).unwrap();
    let root = fs::canonicalize(&t.0).unwrap();
    let target = root.join("gone");
    fs::create_dir(&target).unwrap();
    if !try_link(&target, &root.join("dangling")) {
        eprintln!("SKIPPED: cannot create links here (privilege)");
        return;
    }
    fs::remove_dir(&target).unwrap(); // the link now dangles
    assert_eq!(
        resolve_under(&root, &["dangling"], LinkPolicy::WithinRoot),
        Err(SandboxError::NotFound)
    );
    // and Refuse still says Escape: the link is refused before it is followed
    assert_eq!(
        resolve_under(&root, &["dangling"], LinkPolicy::Refuse),
        Err(SandboxError::Escape)
    );
}
