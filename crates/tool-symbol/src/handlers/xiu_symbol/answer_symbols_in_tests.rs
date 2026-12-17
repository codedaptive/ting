// codechi:test rit
//! `on_disk` keys a file by its path under the root whether the root is given through a symlink or as its real
//! folder: the symlinked root is the macOS form of the Windows verbatim-root mismatch.

#[cfg(unix)]
#[test]
fn zit_on_disk_keys_a_file_under_a_symlinked_root() {
    use super::answer_symbols_in::on_disk;
    use ::shared::test_support::TempDir;

    let tmp = TempDir::new("symbols-in-on-disk");
    std::fs::create_dir_all(tmp.join("real/src")).unwrap();
    std::fs::write(tmp.join("real/src/a.rs"), "fn alpha() {}\n").unwrap();
    std::os::unix::fs::symlink(tmp.join("real"), tmp.join("link")).unwrap();

    let rows = [("symlinked root", tmp.join("link")), ("real root", tmp.join("real"))];
    for (case, root) in rows {
        let found = on_disk(&root, "src/a.rs");
        let (rel, bytes) = found.map(|(_, rel, bytes)| (rel, bytes)).unwrap_or_default();
        assert_eq!(rel, "src/a.rs", "{case}: rel");
        assert_eq!(bytes, b"fn alpha() {}\n", "{case}: bytes");
    }
}
