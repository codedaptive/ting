use super::*;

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
    assert_eq!(
        files.iter().map(|f| (f.path.as_str(), f.status, f.old_path.as_deref())).collect::<Vec<_>>(),
        vec![
            ("new", ChangeStatus::Added, None),
            ("edit", ChangeStatus::Modified, None),
            ("gone", ChangeStatus::Deleted, None),
            ("moved", ChangeStatus::Renamed, Some("old")),
        ]
    );
    assert!(files.iter().all(|f| f.ranges.is_empty() && f.hunks.is_empty() && !f.ranges_unread));
}

#[test]
fn patch_attaches_post_image_ranges_and_hunks() {
    let vcs = FakeVcs::default();
    let patch = "diff --git a/edit b/edit\n--- a/edit\n+++ b/edit\n@@ -2 +2,2 @@\n-old\n+one\n+two\n@@ -8,2 +9,0 @@\n-x\n-y\n";
    vcs.answers.borrow_mut().push_back(answer(paths(), Some(patch)));
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(
        files[1].ranges,
        vec![LineRange { start: 2, end: 3, deletion: false }, LineRange { start: 9, end: 9, deletion: true }]
    );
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
