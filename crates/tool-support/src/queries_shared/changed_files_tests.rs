// codechi:test zit
use std::path::Path;
use super::{changed_files, ChangeStatus, LineRange};
use super::fake_vcs_tests::FakeVcs;
use ::ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, VcsError};

fn root() -> &'static Path { Path::new("/repo") }
fn paths() -> Vec<ChangedPath> {
    vec![
        ChangedPath { path: "new".into(), kind: ChangeKind::Added },
        ChangedPath { path: "edit".into(), kind: ChangeKind::Changed },
        ChangedPath { path: "gone".into(), kind: ChangeKind::Deleted },
        ChangedPath { path: "moved".into(), kind: ChangeKind::Renamed { from: "old".into() } },
    ]
}
fn answer(paths: Vec<ChangedPath>, patch: Option<&str>) -> Result<Option<Changes>, VcsError> {
    Ok(Some(Changes { paths, patch: patch.map(str::to_owned) }))
}

#[test]
fn base_clean_uses_merge_id_and_reports_basis() {
    let vcs = FakeVcs::default();
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    let set = changed_files(&vcs, root(), Some("main")).unwrap();
    assert_eq!(set.basis, "main...HEAD");
    assert_eq!(*vcs.calls.borrow(), vec![ChangesSince::Revision(Revision("merge-id".into()))]);
}

#[test]
fn base_dirty_reports_uncommitted_basis() {
    let vcs = FakeVcs { tracked: Ok(true), ..Default::default() };
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    assert_eq!(changed_files(&vcs, root(), Some("main")).unwrap().basis, "main...HEAD plus uncommitted changes");
}

#[test]
fn dirty_without_base_uses_head_object_id() {
    let vcs = FakeVcs::default();
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    let set = changed_files(&vcs, root(), None).unwrap();
    assert_eq!(set.basis, "working tree vs HEAD");
    assert_eq!(set.files.len(), 4);
    assert_eq!(*vcs.calls.borrow(), vec![ChangesSince::Revision(Revision("head-id".into()))]);
}

#[test]
fn clean_without_base_uses_last_revision_even_when_empty() {
    for (last, expected_count) in [(paths(), 4), (vec![], 0)] {
        let vcs = FakeVcs::default();
        vcs.answers.borrow_mut().extend([answer(vec![], Some("")), answer(last, Some(""))]);
        let set = changed_files(&vcs, root(), None).unwrap();
        assert_eq!(set.basis, "HEAD~1...HEAD");
        assert_eq!(set.files.len(), expected_count);
        assert_eq!(*vcs.calls.borrow(), vec![ChangesSince::Revision(Revision("head-id".into())), ChangesSince::LastRevision]);
    }
}

#[test]
fn unavailable_last_revision_gives_empty_working_tree_set() {
    for last in [Ok(None), Err(VcsError::Unavailable)] {
        let vcs = FakeVcs::default();
        vcs.answers.borrow_mut().extend([answer(vec![], Some("")), last]);
        let set = changed_files(&vcs, root(), None).unwrap();
        assert_eq!(set.basis, "working tree vs HEAD");
        assert!(set.files.is_empty());
    }
}

#[test]
fn option_like_base_is_rejected_without_asking_vcs() {
    let vcs = FakeVcs::default();
    assert!(changed_files(&vcs, root(), Some("-x")).is_none());
    assert!(vcs.calls.borrow().is_empty());
}

#[test]
fn missing_or_failed_merge_base_is_rejected() {
    for ancestor in [Ok(None), Err(VcsError::Unavailable)] {
        let vcs = FakeVcs { ancestor, ..Default::default() };
        assert!(changed_files(&vcs, root(), Some("main")).is_none());
    }
}

#[test]
fn missing_or_failed_changes_are_rejected() {
    for base in [None, Some("main")] {
        for reply in [Ok(None), Err(VcsError::Unavailable)] {
            let vcs = FakeVcs::default();
            vcs.answers.borrow_mut().push_back(reply);
            assert!(changed_files(&vcs, root(), base).is_none());
        }
    }
}

#[test]
fn tracked_changes_error_rejects_base_diff() {
    let vcs = FakeVcs { tracked: Err(VcsError::Unavailable), ..Default::default() };
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    assert!(changed_files(&vcs, root(), Some("main")).is_none());
}

#[test]
fn unresolved_or_failed_head_rejects_diff() {
    for resolution in [Ok(None), Err(VcsError::Unavailable)] {
        let vcs = FakeVcs { resolution, ..Default::default() };
        assert!(changed_files(&vcs, root(), None).is_none());
    }
}

#[test]
fn maps_statuses_and_rename_source_in_order() {
    let vcs = FakeVcs::default();
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(files.iter().map(|f| (f.path.as_str(), f.status, f.old_path.as_deref())).collect::<Vec<_>>(), vec![
        ("new", ChangeStatus::Added, None), ("edit", ChangeStatus::Modified, None),
        ("gone", ChangeStatus::Deleted, None), ("moved", ChangeStatus::Renamed, Some("old")),
    ]);
    assert!(files.iter().all(|f| f.ranges.is_empty() && f.hunks.is_empty() && !f.ranges_unread));
}

#[test]
fn patch_attaches_post_image_ranges_and_hunks() {
    let vcs = FakeVcs::default();
    let patch = "diff --git a/edit b/edit\n--- a/edit\n+++ b/edit\n@@ -2 +2,2 @@\n-old\n+one\n+two\n@@ -8,2 +9,0 @@\n-x\n-y\n";
    vcs.answers.borrow_mut().push_back(answer(paths(), Some(patch)));
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(files[1].ranges, vec![LineRange { start: 2, end: 3, deletion: false }, LineRange { start: 9, end: 9, deletion: true }]);
    assert_eq!(files[1].hunks.len(), 2);
    assert!(!files[1].ranges_unread);
}

#[test]
fn missing_patch_marks_every_file_unread() {
    let vcs = FakeVcs::default();
    vcs.answers.borrow_mut().push_back(answer(paths(), None));
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(files.len(), 4);
    assert!(files.iter().all(|f| f.ranges_unread && f.ranges.is_empty() && f.hunks.is_empty()));
}
