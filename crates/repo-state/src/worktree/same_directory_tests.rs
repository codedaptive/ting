// codechi:test zit
use super::same_directory::same_directory;
use crate::git::temp_dir;

#[test]
fn one_folder_however_it_is_spelled() {
    let dir = temp_dir("same-dir");
    std::fs::create_dir(dir.join("a")).unwrap();
    std::fs::create_dir(dir.join("b")).unwrap();
    assert!(same_directory(&dir.join("a"), &dir.join("a")));
    assert!(same_directory(&dir.join("a"), &dir.join("b/../a")));
    assert!(!same_directory(&dir.join("a"), &dir.join("b")));
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(dir.join("a"), dir.join("link")).unwrap();
        assert!(same_directory(&dir.join("link"), &dir.join("a")));
    }
}
