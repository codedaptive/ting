// codechi:test rit
//! Tests of `write_target_gitignore`: unit cases.

use repo_state::git::temp_dir;
use super::write_target_gitignore::write_target_gitignore;

#[test]
fn s124_gitignore_keeps_existing_bytes() {
    let root = temp_dir("gitignore-existing");
    std::fs::write(root.join(".gitignore"), b"user\0\xff").unwrap();
    write_target_gitignore(&root).unwrap();
    assert_eq!(std::fs::read(root.join(".gitignore")).unwrap(), b"user\0\xff");
}
