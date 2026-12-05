//! `DirFiles` readers: size, offset reads, short reads at end of file and reads past it.
//! Found by mutation: `SeekFrom::Start(offset)`, the end-of-file break, `truncate(got)` and
//! `size: md.len()` could each change without any test failing, because every existing read
//! is `read_at(0, size)`.

use std::fs;
use std::path::PathBuf;

use tftpkit::FileProvider;
use tftpkit::fs::DirFiles;
use tftpkit::sandbox::LinkPolicy;

struct Tmp(PathBuf);

impl Drop for Tmp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn dir_reader_reports_exact_size_and_honours_offset_and_end_of_file() {
    let dir = Tmp(std::env::temp_dir().join(format!("tftpkit-mut-readat-{}", std::process::id())));
    let _ = fs::remove_dir_all(&dir.0);
    fs::create_dir_all(&dir.0).unwrap();
    fs::write(dir.0.join("f"), b"0123456789").unwrap();
    let p = DirFiles::new(&dir.0, LinkPolicy::Refuse).unwrap();
    let mut r = p.open("f").unwrap();

    assert_eq!(r.size(), 10, "size() is the file length, not one more");
    assert_eq!(r.read_at(3, 4).unwrap(), b"3456", "the offset is honoured");
    assert_eq!(
        r.read_at(0, 3).unwrap(),
        b"012",
        "and a later read can go back"
    );
    assert_eq!(
        r.read_at(8, 10).unwrap(),
        b"89",
        "a read crossing the end returns only what exists, not zero padding"
    );
    assert!(
        r.read_at(10, 5).unwrap().is_empty(),
        "a read at the end is empty"
    );
    assert!(
        r.read_at(25, 5).unwrap().is_empty(),
        "a read past the end is empty"
    );
}
