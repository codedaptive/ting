// codechi:test rit
use std::path::Path;

use super::guard_paths::guard_paths;
use super::{RefusalReason, RefusedPath};
use repo_state::git::temp_dir;

#[cfg(unix)]
#[test]
fn accepts_a_file_under_a_symlinked_root() {
    let dir = temp_dir("guard-symlink");
    let real = dir.join("real");
    let root = dir.join("link");
    std::fs::create_dir(&real).unwrap();
    std::fs::write(real.join("a.rs"), "").unwrap();
    std::os::unix::fs::symlink(&real, &root).unwrap();
    assert_eq!(guard_paths(&root, &["a.rs".into()], None).0, ["a.rs"]);
}

#[cfg(windows)]
#[test]
fn accepts_a_file_under_a_verbatim_root() {
    let dir = temp_dir("guard-verbatim");
    let root = std::fs::canonicalize(&dir).unwrap();
    std::fs::write(root.join("a.rs"), "").unwrap();
    assert_eq!(guard_paths(&root, &["a.rs".into()], None).0, ["a.rs"]);
}

#[test]
fn refuses_a_clean_path_under_a_missing_root() {
    let dir = temp_dir("guard-missing");
    let (_, refused) = guard_paths(&dir.join("missing"), &["src/a.rs".into()], None);
    assert_eq!(refused, [RefusedPath { path: "src/a.rs".into(), reason: RefusalReason::OutsideRoot }]);
}

#[test]
fn absolute_and_parent_dir_paths_are_refused_as_outside_the_root() {
    let rows = ["/abs/a.rs", "../a.rs", "src/../../a.rs", "src/../a.rs", "./src/../a.rs"];
    for path in rows {
        let (accepted, refused) = guard_paths(Path::new("/no/such/root"), &[path.to_string()], None);
        assert_eq!(accepted, Vec::<String>::new(), "{path}");
        assert_eq!(refused, [RefusedPath { path: path.into(), reason: RefusalReason::OutsideRoot }], "{path}");
    }
    let all: Vec<String> = rows.iter().map(|path| path.to_string()).collect();
    let (accepted, refused) = guard_paths(Path::new("/no/such/root"), &all, None);
    assert_eq!(accepted, Vec::<String>::new());
    let echoed: Vec<&str> = refused.iter().map(|refusal| refusal.path.as_str()).collect();
    assert_eq!(echoed, ["/abs/a.rs", "../a.rs", "src/../../a.rs", "src/../a.rs", "./src/../a.rs"]);
}
