//! The crate README (packaged) and the repository README must not drift apart.

#[test]
fn crate_readme_and_changelog_match_the_repository_copies() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in ["README.md", "CHANGELOG.md", "LICENSE"] {
        let a = std::fs::read(dir.join(name)).expect("crate copy");
        let b = std::fs::read(dir.join("../..").join(name)).expect("repository copy");
        assert_eq!(
            a, b,
            "{name} differs between crates/tftpkit and the repository root"
        );
    }
}
