// codechi:test zut
//! `csharp_parent_dir`: `path.posix.dirname`, the root as `None` (fork `name-matcher.ts:8000`, `8086`).

use super::csharp_parent_dir::csharp_parent_dir;

#[test]
fn csharp_parent_dir_of_nested_and_root_paths() {
    assert_eq!(csharp_parent_dir("src/App/Program.cs"), Some("src/App"));
    assert_eq!(csharp_parent_dir("src/App"), Some("src"));
    assert_eq!(csharp_parent_dir("src"), None);
    assert_eq!(csharp_parent_dir("Program.cs"), None);
    assert_eq!(csharp_parent_dir("/Program.cs"), None);
}
