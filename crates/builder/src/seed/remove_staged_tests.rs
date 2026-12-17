// codechi:test rit
//! Tests of `remove_staged`: unit cases.

use ::search::search::corpus::search_sidecar_path;
use repo_state::git::temp_dir;
use store::location::DATABASE_FILENAME;
use super::remove_staged::remove_staged;

#[test]
fn s124_remove_staged_removes_only_staged_side_files_and_sidecar_copies() {
    let root = temp_dir("remove-staged");
    let removed = ["stage", "stage-wal", "stage-shm", "stage-journal", "stage-search.db", "stage-search-base-2.db"];
    let sidecar = search_sidecar_path(&root.join(DATABASE_FILENAME));
    let sidecar_name = sidecar.file_name().unwrap().to_str().unwrap();
    let kept = ["foreign", sidecar_name, "other-search.db"];
    for name in removed.iter().chain(kept.iter()) {
        std::fs::write(root.join(name), name).unwrap();
    }
    remove_staged(&root.join("stage"));
    for name in removed {
        assert!(!root.join(name).exists(), "{name}");
    }
    for name in kept {
        assert_eq!(std::fs::read_to_string(root.join(name)).unwrap(), name);
    }
}
