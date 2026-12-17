// codechi:test rit
//! Tests of `clone_or_copy`: the plain-copy case (non-macOS) at the top level; the macOS cases that run `/bin/cp` as a child process on APFS (clone, and the copy after a refused clone) in `mod integration`.

#[cfg(not(target_os = "macos"))]
#[test]
fn s124_copy_preserves_bytes_and_reports_copy() {
    use repo_state::git::temp_dir;
    use super::{clone_or_copy::clone_or_copy, SeedMethod};
    let root = temp_dir("copy-seed");
    let source = root.join("source");
    let staged = root.join("staged");
    std::fs::write(&source, b"source\0bytes\xff").unwrap();
    assert_eq!(clone_or_copy(&source, &staged).unwrap(), SeedMethod::Copy);
    assert_eq!(std::fs::read(staged).unwrap(), b"source\0bytes\xff");
}

#[cfg(target_os = "macos")]
mod integration {
    use repo_state::git::temp_dir;

    use super::super::{clone_or_copy::clone_or_copy, SeedMethod};

    const BYTES: &[u8] = b"source\0bytes\xff";

    #[test]
    fn on_apfs_bin_cp_clones_the_source_with_its_bytes() {
        let root = temp_dir("clone-seed-apfs");
        let source = root.join("source");
        let staged = root.join("staged");
        std::fs::write(&source, BYTES).unwrap();
        assert_eq!(clone_or_copy(&source, &staged).unwrap(), SeedMethod::Clone);
        assert_eq!(std::fs::read(&staged).unwrap(), BYTES);
        assert_eq!(std::fs::read(&source).unwrap(), BYTES, "the source is left as it was");
    }

    #[test]
    fn a_clone_bin_cp_refuses_is_replaced_by_a_copy_after_removing_what_cp_left_at_the_staging_name() {
        let root = temp_dir("clone-seed-refused");
        let source = root.join("source");
        let staged = root.join("staged");
        std::fs::write(&source, BYTES).unwrap();
        // A symlink into a folder that does not exist: `cp -c` fails on it ("clonefile failed"), and a copy that
        // followed it would fail too, so only removing it first lets the copy land.
        std::os::unix::fs::symlink(root.join("missing/folder/db"), &staged).unwrap();
        assert_eq!(clone_or_copy(&source, &staged).unwrap(), SeedMethod::Copy);
        assert!(!std::fs::symlink_metadata(&staged).unwrap().is_symlink(), "the staging name is a file now");
        assert_eq!(std::fs::read(&staged).unwrap(), BYTES);
    }
}
