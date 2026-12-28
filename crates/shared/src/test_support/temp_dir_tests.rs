// codechi:test zut

use super::TempDir;

#[test]
fn the_folder_exists_while_held_and_is_removed_on_drop() {
    let path = {
        let dir = TempDir::new("temp-dir-test");
        std::fs::write(dir.join("a.txt"), "x").expect("write");
        assert!(dir.path.is_dir() && dir.join("a.txt").is_file());
        dir.path.clone()
    };
    assert!(!path.exists());
}

#[test]
fn two_folders_with_one_tag_differ() {
    let (a, b) = (TempDir::new("same"), TempDir::new("same"));
    assert_ne!(a.path, b.path);
}

mod integration {
    use super::TempDir;

    #[test]
    fn zit_path_is_the_canonical_root() {
        let dir = TempDir::new("canonical-root");
        assert_eq!(dir.path, crate::git::canonical_path(&dir.path));
        #[cfg(windows)]
        assert!(!dir.path.to_string_lossy().starts_with(r"\\?\"));
    }
}
