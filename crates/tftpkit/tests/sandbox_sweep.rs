//! Hostile-input sweep for the path sandbox, and file-system escape checks.
#![allow(
    clippy::cast_possible_truncation,
    clippy::assert_is_empty,
    clippy::field_reassign_with_default,
    clippy::too_many_lines,
    clippy::unnecessary_wraps
)] // test code: seeded generators and fixtures cast and assign freely

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{SplitMix64, fuzz_iterations};
use tftpkit::FileError;
use tftpkit::FileProvider;
use tftpkit::fs::DirFiles;
use tftpkit::sandbox::{LinkPolicy, SandboxError, validate_name};

const MAX: usize = 255;

#[test]
fn accepted_names() {
    for ok in [
        "pxelinux.0",
        "boot/grub/x64.efi",
        "a",
        "A-b_c.d/e+f,g=h@i",
        "bootx64.efi",
        "con-sole", // not a device name
        "console.txt",
        "COM10",
        "COM0",
        "lpt",
        "x.y.z",
        ".hidden",
        "dir/.hidden",
        "a b/c d",
        "$boot",
        "~tmp",
    ] {
        assert!(validate_name(ok, MAX).is_ok(), "{ok:?} should be accepted");
    }
}

#[test]
fn hostile_names_are_refused() {
    use SandboxError as E;
    let long = "a".repeat(256);
    let long_path = "a/".repeat(200);
    let table: Vec<(&str, E)> = vec![
        ("", E::Empty),
        ("..", E::ParentDir),
        ("../x", E::ParentDir),
        ("x/..", E::ParentDir),
        ("x/../y", E::ParentDir),
        ("a/b/../../../etc/passwd", E::ParentDir),
        ("./x", E::CurrentDir),
        ("x/./y", E::CurrentDir),
        (".", E::CurrentDir),
        ("/etc/passwd", E::Absolute),
        ("/", E::Absolute),
        ("//server/share", E::Absolute),
        ("\\x", E::Backslash),
        ("a\\b", E::Backslash),
        ("..\\x", E::Backslash),
        ("\\\\server\\share", E::Backslash),
        ("C:", E::Colon),
        ("C:/x", E::Colon),
        ("c:x", E::Colon),
        ("x:y", E::Colon),
        ("file.txt:stream", E::Colon),
        ("file::$DATA", E::Colon),
        ("a\0b", E::Nul),
        ("\0", E::Nul),
        ("a\nb", E::ControlChar),
        ("a\tb", E::ControlChar),
        ("a\x7fb", E::ControlChar),
        ("a\x1bb", E::ControlChar),
        ("a//b", E::EmptyComponent),
        ("a/", E::EmptyComponent),
        ("CON", E::ReservedDeviceName),
        ("con", E::ReservedDeviceName),
        ("Nul", E::ReservedDeviceName),
        ("aux.txt", E::ReservedDeviceName),
        ("dir/PRN", E::ReservedDeviceName),
        ("dir/prn.tar.gz", E::ReservedDeviceName),
        ("COM1", E::ReservedDeviceName),
        ("com9.bin", E::ReservedDeviceName),
        ("LPT1", E::ReservedDeviceName),
        ("lpt9", E::ReservedDeviceName),
        ("CONIN$", E::ReservedDeviceName),
        ("CONOUT$", E::ReservedDeviceName),
        ("CON .txt", E::ReservedDeviceName),
        ("a<b", E::InvalidChar),
        ("a>b", E::InvalidChar),
        ("a|b", E::InvalidChar),
        ("a?b", E::InvalidChar),
        ("a*b", E::InvalidChar),
        ("a\"b", E::InvalidChar),
        ("caf\u{e9}", E::InvalidChar),
        ("\u{ff0e}\u{ff0e}/x", E::InvalidChar), // fullwidth dots
        ("\u{202e}gpj.exe", E::InvalidChar),
        ("x\u{200b}", E::InvalidChar),
        ("a.", E::TrailingDotOrSpace),
        ("a ", E::TrailingDotOrSpace),
        ("dir./x", E::TrailingDotOrSpace),
        ("dir /x", E::TrailingDotOrSpace),
        ("...", E::TrailingDotOrSpace),
        ("..../x", E::TrailingDotOrSpace),
        (long.as_str(), E::TooLong),
        (long_path.as_str(), E::TooLong),
    ];
    for (name, want) in table {
        assert_eq!(validate_name(name, MAX), Err(want.clone()), "{name:?}");
    }
    // limit is on total bytes and is configurable
    assert!(validate_name(&"a".repeat(255), 255).is_ok());
    assert!(validate_name("abcd", 3).is_err());
}

/// Property: build names from dangerous fragments; whatever is accepted must, when joined
/// under a root and lexically normalised, stay strictly inside it and contain none of the
/// forbidden characters.
#[test]
fn random_fragment_names_never_escape_lexically() {
    const FRAGS: &[&str] = &[
        "..", ".", "/", "//", "\\", ":", "a", "b", "CON", "nul", "com1", ".txt", " ", "%2e%2e",
        "%2f", "\0", "\u{202e}", "~", "$", "..;", "...", "x.", "C:", "/..", "../", "\n", "é",
        "a.b", "-", "boot", "NUL.", "con.", "*", "?",
    ];
    let mut rng = SplitMix64(0x5A4D);
    let mut accepted = 0u64;
    for _ in 0..fuzz_iterations(100_000) {
        let n = 1 + rng.below(6) as usize;
        let name: String = (0..n)
            .map(|_| FRAGS[rng.below(FRAGS.len() as u64) as usize])
            .collect();
        let Ok(parts) = validate_name(&name, MAX) else {
            continue;
        };
        accepted += 1;
        assert!(!parts.is_empty());
        let mut depth = 0i64;
        for p in &parts {
            assert!(!p.is_empty() && *p != "." && *p != "..", "{name:?}");
            assert!(!p.contains(['\\', ':', '\0', '\n']), "{name:?}");
            assert!(p.is_ascii(), "{name:?}");
            assert!(!p.ends_with('.') && !p.ends_with(' '), "{name:?}");
            depth += 1;
        }
        assert!(depth >= 1);
        let joined = Path::new("root").join(parts.iter().collect::<PathBuf>());
        assert!(joined.starts_with("root") && joined.components().count() == 1 + parts.len());
        assert!(!name.starts_with('/'));
    }
    assert!(accepted > 0, "sweep never produced an acceptable name");
}

struct Tmp(PathBuf);

impl Tmp {
    fn new(tag: &str) -> Self {
        let p = std::env::temp_dir().join(format!("tftpkit-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
}

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read_all(p: &DirFiles, name: &str) -> Result<Vec<u8>, FileError> {
    let mut r = p.open(name)?;
    r.read_at(0, usize::try_from(r.size()).unwrap())
}

#[test]
fn dir_files_serves_inside_root_and_refuses_the_rest() {
    let t = Tmp::new("serve");
    let root = t.0.join("root");
    fs::create_dir_all(root.join("boot")).unwrap();
    fs::write(root.join("boot/a.bin"), b"hello").unwrap();
    fs::write(t.0.join("secret.txt"), b"secret").unwrap();
    // a sibling whose name starts with the root's name: prefix confusion must not matter
    fs::create_dir_all(t.0.join("root2")).unwrap();
    fs::write(t.0.join("root2/x"), b"x").unwrap();
    let p = DirFiles::new(&root, LinkPolicy::Refuse).unwrap();

    assert_eq!(read_all(&p, "boot/a.bin").unwrap(), b"hello");
    assert!(matches!(p.open("boot/missing"), Err(FileError::NotFound)));
    assert!(matches!(p.open("nodir/x"), Err(FileError::NotFound)));
    assert!(
        matches!(p.open("boot"), Err(FileError::AccessDenied)),
        "directories are not files"
    );
    for bad in [
        "../secret.txt",
        "../root2/x",
        "boot/../../secret.txt",
        "/etc/passwd",
        "boot\\a.bin",
    ] {
        assert!(matches!(p.open(bad), Err(FileError::AccessDenied)), "{bad}");
    }
}

fn try_symlink_dir(target: &Path, link: &Path) -> bool {
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(target, link).is_ok()
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

fn try_symlink_file(target: &Path, link: &Path) -> bool {
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_file(target, link).is_ok()
    }
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).is_ok()
    }
}

#[cfg(windows)]
fn try_junction(target: &Path, link: &Path) -> bool {
    std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .is_ok_and(|o| o.status.success())
}

#[cfg(not(windows))]
fn try_junction(_: &Path, _: &Path) -> bool {
    false
}

#[test]
fn symlink_escape_is_refused() {
    let t = Tmp::new("symlink");
    let root = t.0.join("root");
    let outside = t.0.join("outside");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), b"secret").unwrap();
    fs::write(root.join("ok.txt"), b"ok").unwrap();

    let dir_ok = try_symlink_dir(&outside, &root.join("dirlink"));
    let file_ok = try_symlink_file(&outside.join("secret.txt"), &root.join("filelink"));
    let inner_ok = try_symlink_file(&root.join("ok.txt"), &root.join("inner"));
    if !(dir_ok || file_ok) {
        eprintln!("SKIPPED: cannot create symlinks here (privilege)");
        return;
    }
    for policy in [LinkPolicy::Refuse, LinkPolicy::WithinRoot] {
        let p = DirFiles::new(&root, policy).unwrap();
        if dir_ok {
            assert!(
                matches!(p.open("dirlink/secret.txt"), Err(FileError::AccessDenied)),
                "{policy:?}"
            );
        }
        if file_ok {
            assert!(
                matches!(p.open("filelink"), Err(FileError::AccessDenied)),
                "{policy:?}"
            );
        }
    }
    if inner_ok {
        let strict = DirFiles::new(&root, LinkPolicy::Refuse).unwrap();
        assert!(matches!(strict.open("inner"), Err(FileError::AccessDenied)));
        let lax = DirFiles::new(&root, LinkPolicy::WithinRoot).unwrap();
        assert_eq!(read_all(&lax, "inner").unwrap(), b"ok");
    }
}

#[test]
fn junction_escape_is_refused() {
    let t = Tmp::new("junction");
    let root = t.0.join("root");
    let outside = t.0.join("outside");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("secret.txt"), b"secret").unwrap();
    if !try_junction(&outside, &root.join("junc")) {
        eprintln!("SKIPPED: junctions are Windows only");
        return;
    }
    for policy in [LinkPolicy::Refuse, LinkPolicy::WithinRoot] {
        let p = DirFiles::new(&root, policy).unwrap();
        assert!(
            matches!(p.open("junc/secret.txt"), Err(FileError::AccessDenied)),
            "{policy:?}"
        );
    }
}

#[test]
fn in_root_junction_follows_link_policy() {
    let t = Tmp::new("junction-in");
    let root = t.0.join("root");
    fs::create_dir_all(root.join("real")).unwrap();
    fs::write(root.join("real/f.bin"), b"data").unwrap();
    if !try_junction(&root.join("real"), &root.join("alias")) {
        eprintln!("SKIPPED: junctions are Windows only");
        return;
    }
    let strict = DirFiles::new(&root, LinkPolicy::Refuse).unwrap();
    assert!(matches!(
        strict.open("alias/f.bin"),
        Err(FileError::AccessDenied)
    ));
    let lax = DirFiles::new(&root, LinkPolicy::WithinRoot).unwrap();
    assert_eq!(read_all(&lax, "alias/f.bin").unwrap(), b"data");
}

/// Tag a file or empty directory with a reparse tag that std does not call a symlink
/// (`AppExecLink`, cloud placeholders, `LX_SYMLINK`, ...). Safe Rust cannot issue
/// `FSCTL_SET_REPARSE_POINT`, so a PowerShell child does it; returns false when that is not
/// possible, and the test reports SKIPPED.
#[cfg(windows)]
fn try_plain_reparse(path: &Path, tag: u32, is_dir: bool, script_dir: &Path) -> bool {
    const SCRIPT: &str = r#"
param([string]$Path, [string]$Tag, [string]$Dir)
Add-Type -TypeDefinition @"
using System; using System.Runtime.InteropServices; using Microsoft.Win32.SafeHandles;
public static class RP {
 [DllImport("kernel32.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern SafeFileHandle CreateFileW(string n,uint a,uint s,IntPtr sa,uint d,uint f,IntPtr t);
 [DllImport("kernel32.dll",SetLastError=true)] static extern bool DeviceIoControl(SafeFileHandle h,uint c,byte[] i,uint il,IntPtr o,uint ol,out uint r,IntPtr ov);
 public static int Set(string path, uint tag, bool dir) {
  var h = CreateFileW(path,0x40000000,3,IntPtr.Zero,3,0x00200000u|(dir?0x02000000u:0u),IntPtr.Zero);
  if (h.IsInvalid) return Marshal.GetLastWin32Error();
  byte[] b = new byte[12];
  BitConverter.GetBytes(tag).CopyTo(b,0);
  BitConverter.GetBytes((ushort)4).CopyTo(b,4);
  uint r; bool ok = DeviceIoControl(h,0x000900A4,b,12,IntPtr.Zero,0,out r,IntPtr.Zero);
  int e = ok ? 0 : Marshal.GetLastWin32Error(); h.Dispose(); return e;
 }
}
"@
exit ([RP]::Set($Path, [uint32]$Tag, $Dir -eq "1"))
"#;
    let script = script_dir.join("set-reparse.ps1");
    if fs::write(&script, SCRIPT).is_err() {
        return false;
    }
    std::process::Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(&script)
        .arg(path)
        .arg(tag.to_string())
        .arg(if is_dir { "1" } else { "0" })
        .output()
        .is_ok_and(|o| o.status.success())
}

/// A reparse point whose tag is neither `IO_REPARSE_TAG_SYMLINK` nor
/// `IO_REPARSE_TAG_MOUNT_POINT` is not `is_symlink()` to std, and it stays inside the root,
/// so neither the symlink test nor the canonical-root check refuses it. Only the
/// `is_reparse` attribute test does. Without that clause the walk goes on to `canonicalize`,
/// which fails on the unhandled tag (an `Io` error, not `Escape`).
#[cfg(windows)]
#[test]
fn plain_reparse_point_is_refused_by_attribute_alone() {
    use tftpkit::sandbox::resolve_under;
    const TAG_UNHANDLED: u32 = 0x8000_0024; // a Microsoft tag with no handler here
    let t = Tmp::new("reparse-plain");
    let scripts = t.0.join("scripts");
    let root = t.0.join("root");
    fs::create_dir_all(&scripts).unwrap();
    fs::create_dir_all(root.join("rdir")).unwrap();
    fs::write(root.join("rfile.bin"), b"x").unwrap();
    fs::write(root.join("ok.bin"), b"ok").unwrap();
    let file_ok = try_plain_reparse(&root.join("rfile.bin"), TAG_UNHANDLED, false, &scripts);
    let dir_ok = try_plain_reparse(&root.join("rdir"), TAG_UNHANDLED, true, &scripts);
    if !(file_ok && dir_ok) {
        eprintln!("SKIPPED: cannot set a plain reparse tag here (powershell or file system)");
        return;
    }
    // the premise: std does not see these as symlinks
    for n in ["rfile.bin", "rdir"] {
        let md = fs::symlink_metadata(root.join(n)).unwrap();
        assert!(!md.file_type().is_symlink(), "{n}: premise");
    }
    let canon = fs::canonicalize(&root).unwrap();
    assert_eq!(
        resolve_under(&canon, &["rfile.bin"], LinkPolicy::Refuse),
        Err(SandboxError::Escape)
    );
    assert_eq!(
        resolve_under(&canon, &["rdir"], LinkPolicy::Refuse),
        Err(SandboxError::Escape)
    );
    let strict = DirFiles::new(&root, LinkPolicy::Refuse).unwrap();
    assert!(matches!(
        strict.open("rfile.bin"),
        Err(FileError::AccessDenied)
    ));
    // WithinRoot does not refuse on the attribute; the unhandled tag then cannot be opened
    // at all, so it is still not served.
    let lax = DirFiles::new(&root, LinkPolicy::WithinRoot).unwrap();
    assert!(lax.open("rfile.bin").is_err());
    // a neighbour without the tag is unaffected
    assert_eq!(read_all(&strict, "ok.bin").unwrap(), b"ok");
}

#[test]
fn symlink_availability_is_reported() {
    // `symlink_escape_is_refused` returns early without privilege; say so on stdout too,
    // where `cargo test -- --nocapture` and the CI log show it next to the result.
    let t = Tmp::new("symlink-probe");
    fs::write(t.0.join("target"), b"t").unwrap();
    let can = try_symlink_file(&t.0.join("target"), &t.0.join("probe"));
    println!(
        "symlink creation: {}",
        if can {
            "available (symlink_escape_is_refused runs)"
        } else {
            "SKIPPED (no privilege: symlink_escape_is_refused returns early)"
        }
    );
}

#[test]
fn nested_regular_file_missing_file_and_directory() {
    use tftpkit::sandbox::resolve_under;
    let t = Tmp::new("nested");
    let root = t.0.join("root");
    fs::create_dir_all(root.join("a/b")).unwrap();
    fs::write(root.join("a/b/c.bin"), b"deep").unwrap();
    let canon = fs::canonicalize(&root).unwrap();
    for policy in [LinkPolicy::Refuse, LinkPolicy::WithinRoot] {
        let got = resolve_under(&canon, &["a", "b", "c.bin"], policy).unwrap();
        assert_eq!(got, canon.join("a").join("b").join("c.bin"), "{policy:?}");
        assert_eq!(
            resolve_under(&canon, &["a", "b", "missing"], policy),
            Err(SandboxError::NotFound),
            "{policy:?}"
        );
        assert_eq!(
            resolve_under(&canon, &["nodir", "x"], policy),
            Err(SandboxError::NotFound),
            "{policy:?}"
        );
        let p = DirFiles::new(&root, policy).unwrap();
        assert_eq!(read_all(&p, "a/b/c.bin").unwrap(), b"deep");
        assert!(matches!(p.open("a/b/missing"), Err(FileError::NotFound)));
        assert!(matches!(p.open("a/b"), Err(FileError::AccessDenied)));
        assert!(matches!(p.open("a"), Err(FileError::AccessDenied)));
    }
}
