use vcs_fake::Repository;
use ::ccvcslib::{ChangeKind, ChangedPath, Changes, ChangesSince, Revision, VcsError};
use std::path::Path;
use tool_support_diff::{changed_files, ChangeStatus, LineRange};

fn checkout() -> Repository {
    Repository {
        resolution: Some(Ok(Some(Revision("head-id".into())))),
        ancestor: Some(Ok(Some(Revision("merge-id".into())))),
        tracked: Some(Ok(false)),
        ..Default::default()
    }
}

fn root() -> &'static Path {
    Path::new("/repo")
}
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
fn the_base_diff_uses_the_merge_id_and_reports_tracked_changes() {
    for (tracked, basis) in [(false, "main...HEAD"), (true, "main...HEAD plus uncommitted changes")] {
        let vcs = Repository { tracked: Some(Ok(tracked)), ..checkout() };
        vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
        let set = changed_files(&vcs, root(), Some("main")).unwrap();
        assert_eq!(set.basis, basis);
        assert_eq!(*vcs.asked.borrow(), vec![ChangesSince::Revision(Revision("merge-id".into()))]);
    }
}
#[test]
fn dirty_without_base_uses_head_object_id() {
    let vcs = checkout();
    vcs.answers.borrow_mut().push_back(answer(paths(), Some("")));
    let set = changed_files(&vcs, root(), None).unwrap();
    assert_eq!(set.basis, "working tree vs HEAD");
    assert_eq!(set.files.len(), 4);
    assert_eq!(*vcs.asked.borrow(), vec![ChangesSince::Revision(Revision("head-id".into()))]);
}

#[test]
fn clean_without_base_uses_last_revision_even_when_empty() {
    for (last, expected_count) in [(paths(), 4), (vec![], 0)] {
        let vcs = checkout();
        vcs.answers.borrow_mut().extend([answer(vec![], Some("")), answer(last, Some(""))]);
        let set = changed_files(&vcs, root(), None).unwrap();
        assert_eq!(set.basis, "HEAD~1...HEAD");
        assert_eq!(set.files.len(), expected_count);
        assert_eq!(
            *vcs.asked.borrow(),
            vec![ChangesSince::Revision(Revision("head-id".into())), ChangesSince::LastRevision]
        );
    }
}

#[path = "changed_files_unavailable.rs"]
mod unavailable;
