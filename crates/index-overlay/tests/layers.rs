use index_git::INDEXED_AT_COMMIT_KEY;
use index_overlay::{base_claim, overlay_changes, OverlayError, FOLD_IN_KEY};
use repo_state::{
    git::{fake_vcs::FakeVcs, temp_dir},
    ChangeKind, ChangedPath, Revision,
};
use store::Store;

#[test]
fn a_fold_prevents_a_new_base_claim_and_an_incomplete_job_is_reported() {
    let dir = temp_dir("base");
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
    let vcs = FakeVcs {
        revision: Box::new(|_| Ok(Revision("head".into()))),
        changed_between: Box::new(|_, _, _| {
            Ok(vec![
                ChangedPath { path: "sparse".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "edited".into(), kind: ChangeKind::Changed },
                ChangedPath { path: "deleted".into(), kind: ChangeKind::Deleted },
            ])
        }),
        dirty_paths: Box::new(|_| Ok(vec!["edited".into(), "gone".into(), "added".into()])),
        ..FakeVcs::default()
    };
    let changes = overlay_changes(&vcs, std::path::Path::new("."), &Revision("base".into()), &|p| {
        matches!(p, "added" | "edited")
    })
    .unwrap();
    assert_eq!(changes.changed, ["added", "edited"]);
    assert_eq!(changes.removed, ["deleted", "gone"]);
}
