use graph_data::status::INDEXED_AT_COMMIT_KEY;
use index_overlay::{base_claim, overlay_changes, OverlayError, FOLD_IN_KEY};
use vcs_fake::Repository;
use shared::test_support::TempDir;
use ccvcslib::Vcs;
use vcs_steps::Step;
use store_handle::Store;

#[test]
fn a_fold_prevents_a_new_base_claim_and_an_incomplete_job_is_reported() {
    let dir = TempDir::new("base");
    let store = Store::open_writer(&dir.join("base.db")).unwrap();
    assert!(matches!(base_claim(&store), Err(OverlayError::BaseMoving)));
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "head", 1).unwrap();
    store.begin_index_job(2).unwrap();
    let claim = base_claim(&store).unwrap();
    assert!(claim.job_under_way);
    assert_eq!(claim.commit, "head");
    store.set_metadata(FOLD_IN_KEY, "pending", 3).unwrap();
    assert!(matches!(base_claim(&store), Err(OverlayError::BaseMoving)));
}

#[test]
fn an_absent_sparse_path_stays_in_the_base_while_deleted_or_dirty_paths_are_removed() {
    let vcs = Repository::default();
    let root = std::path::Path::new(".");
    vcs.make_repository(root).unwrap();
    for path in ["sparse", "edited", "deleted", "gone"] {
        vcs.apply(root, Step::Write(path, "original")).unwrap();
    }
    vcs.stage_all(root).unwrap();
    let base = vcs.commit_index(root, "a", "a@b", "base").unwrap();
    for step in [Step::Write("sparse", "new"), Step::Write("edited", "new"), Step::Remove("deleted")] {
        vcs.apply(root, step).unwrap();
    }
    vcs.stage_all(root).unwrap();
    vcs.commit_index(root, "a", "a@b", "head").unwrap();
    for step in [Step::LeaveOut("sparse"), Step::Write("edited", "dirty"), Step::Remove("gone"), Step::Write("added", "new")] {
        vcs.apply(root, step).unwrap();
    }
    let changes = overlay_changes(&vcs, root, &base, &|p| {
        matches!(p, "added" | "edited")
    })
    .unwrap();
    assert_eq!(changes.changed, ["added", "edited"]);
    assert_eq!(changes.removed, ["deleted", "gone"]);
}

#[test]
fn fold_skips_the_environment_folder_without_scan_settings() {
    use index_git::{scope_digest, INDEXED_DIRTY_PATHS_KEY, SCOPE_DIGEST_KEY};
    use index_overlay::fold_in;
    use index_types::IndexOptions;
    use std::process::Command;

    // Inject the folder only into this case, without changing other tests' environment.
    if std::env::var("CCTING_DIR").as_deref() != Ok(".side-index") {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "fold_skips_the_environment_folder_without_scan_settings"])
            .env("CCTING_DIR", ".side-index")
            .output().unwrap();
        let report = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success() && report.contains("1 passed"), "{report}");
        return;
    }

    let dir = TempDir::new("fold-folder");
    let root = dir.join("project");
    std::fs::create_dir(&root).unwrap();
    let store = Store::open_writer(&dir.join("base.db")).unwrap();
    let vcs = Repository::default();
    vcs.make_repository(&root).unwrap();
    let base = vcs.commit_index(&root, "a", "a@b", "base").unwrap();
    vcs.commit_index(&root, "a", "a@b", "head").unwrap();
    vcs.apply(&root, Step::Write(".side-index/data.rs", "fn data() {}")).unwrap();
    let digest = scope_digest(&vcs, &root);
    let dirty = serde_json::json!({"commit": base.0, "paths": []}).to_string();
    let metadata = [
        (INDEXED_AT_COMMIT_KEY, base.0.as_str()),
        (INDEXED_DIRTY_PATHS_KEY, &dirty),
        (SCOPE_DIGEST_KEY, &digest),
    ];
    store.finish_index_job(&Default::default(), &metadata, 1).unwrap();
    let result = fold_in(&root, &store, &vcs, &IndexOptions::default(), &mut None, &mut |_| {}, None).unwrap();
    assert!(result.is_none());
}
