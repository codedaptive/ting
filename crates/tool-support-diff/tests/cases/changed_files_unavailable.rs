use super::*;

#[test]
fn unavailable_last_revision_gives_empty_working_tree_set() {
    for fail in [false, true] {
        let vcs = checkout();
        if fail {
            commit(&vcs);
            vcs.apply(root(), Step::Fail("changes.last_revision", VcsError::Unavailable)).unwrap();
        }
        let set = changed_files(&vcs, root(), None).unwrap();
        assert_eq!(set.basis, "working tree vs HEAD");
        assert!(set.files.is_empty());
    }
}

#[test]
fn option_like_base_is_rejected_without_asking_vcs() {
    let vcs = checkout();
    assert!(changed_files(&vcs, root(), Some("-x")).is_none());
    assert!(vcs.asked.borrow().is_empty());
}

#[test]
fn missing_or_failed_merge_base_is_rejected() {
    for fail in [false, true] {
        let vcs = checkout();
        if fail {
            vcs.apply(root(), Step::Fail("common_ancestor", VcsError::Unavailable)).unwrap();
        } else {
            vcs.apply(root(), Step::Orphan).unwrap();
            commit(&vcs);
        }
        assert!(changed_files(&vcs, root(), Some("main")).is_none());
    }
}

#[test]
fn failed_changes_are_rejected() {
    for base in [None, Some("main")] {
        let vcs = checkout();
        vcs.apply(root(), Step::Fail("changes", VcsError::Unavailable)).unwrap();
        assert!(changed_files(&vcs, root(), base).is_none());
    }
}

#[test]
fn tracked_changes_error_rejects_base_diff() {
    let vcs = checkout();
    stage_edits(&vcs);
    vcs.apply(root(), Step::Fail("tracked_changes", VcsError::Unavailable)).unwrap();
    assert!(changed_files(&vcs, root(), Some("main")).is_none());
}

#[test]
fn unresolved_or_failed_head_rejects_diff() {
    for fail in [false, true] {
        let vcs = Repository::default();
        vcs.make_repository(root()).unwrap();
        if fail { vcs.apply(root(), Step::Fail("resolve_revision", VcsError::Unavailable)).unwrap(); }
        assert!(changed_files(&vcs, root(), None).is_none());
    }
}

#[test]
fn maps_statuses_and_rename_source_in_order() {
    let vcs = checkout();
    stage_edits(&vcs);
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(
        files.iter().map(|f| (f.path.as_str(), f.status, f.old_path.as_deref())).collect::<Vec<_>>(),
        vec![
            ("edit", ChangeStatus::Modified, None),
            ("gone", ChangeStatus::Deleted, None),
            ("moved", ChangeStatus::Renamed, Some("old")),
            ("new", ChangeStatus::Added, None),
        ]
    );
    assert!(files.iter().all(|f| !f.ranges_unread));
}

#[test]
fn patch_attaches_post_image_ranges_and_hunks() {
    let vcs = checkout();
    stage_edits(&vcs);
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(
        files[0].ranges,
        vec![LineRange { start: 2, end: 3, deletion: false }, LineRange { start: 9, end: 9, deletion: true }]
    );
    assert_eq!(files[0].hunks.len(), 2);
    assert!(!files[0].ranges_unread);
}

#[test]
fn missing_patch_marks_every_file_unread() {
    let vcs = checkout();
    stage_edits(&vcs);
    vcs.apply(root(), Step::Fail("patch", VcsError::Failed("missing blob".into()))).unwrap();
    let files = changed_files(&vcs, root(), Some("main")).unwrap().files;
    assert_eq!(files.len(), 4);
    assert!(files.iter().all(|f| f.ranges_unread && f.ranges.is_empty() && f.hunks.is_empty()));
}
