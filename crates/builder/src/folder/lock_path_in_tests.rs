// codechi:test rit
//! Tests of `lock_path_in` for a named folder: a real temp root, since the path is of the canonical root.

use repo_state::git::temp_dir;

use super::lock_path_in;

#[test]
fn lock_path_in_is_in_the_named_folder_of_the_canonical_root() {
    let root = temp_dir("lock-path-in");
    std::fs::create_dir(root.join("sub")).unwrap();
    let canonical = std::fs::canonicalize(&root).unwrap();
    let rows = [
        (root.to_path_buf(), Some("cg-alt"), "writer.pid", canonical.join("cg-alt/writer.pid")),
        (root.to_path_buf(), Some("cg-alt"), "rebuild.pid", canonical.join("cg-alt/rebuild.pid")),
        (root.join("sub/.."), Some("cg-alt"), "writer.pid", canonical.join("cg-alt/writer.pid")),
        (root.to_path_buf(), Some(" cg-alt "), "writer.pid", canonical.join("cg-alt/writer.pid")),
    ];
    for (spelling, folder, lock_file, expected) in rows {
        assert_eq!(lock_path_in(&spelling, folder, lock_file), expected, "{spelling:?} {folder:?} {lock_file}");
    }
}
