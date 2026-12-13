use ccvcslib::{ChangesSince, Revision, Vcs, VcsError};
use std::path::Path;
use tool_support_diff::{changed_files, ChangeStatus, LineRange};
use vcs_fake::Repository;
use vcs_steps::Step;

fn root() -> &'static Path {
    Path::new("/repo")
}

fn commit(vcs: &Repository) -> Revision {
    vcs.stage_all(root()).unwrap();
    vcs.commit_index(root(), "a", "a@b", "snapshot").unwrap()
}

fn checkout() -> Repository {
    let vcs = Repository::default();
    vcs.make_repository(root()).unwrap();
    for (path, body) in [("edit", "1\nold\n3\n4\n5\n6\n7\n8\nx\ny\n"), ("gone", "remove"), ("old", "move")] {
        vcs.apply(root(), Step::Write(path, body)).unwrap();
    }
    commit(&vcs);
    vcs.apply(root(), Step::Tag("main")).unwrap();
    vcs
}

fn stage_edits(vcs: &Repository) {
    for step in [
        Step::Write("edit", "1\none\ntwo\n3\n4\n5\n6\n7\n8\n"),
        Step::Remove("gone"), Step::Remove("old"),
        Step::Write("new", "added"), Step::Write("moved", "move"),
    ] {
        vcs.apply(root(), step).unwrap();
    }
    vcs.stage_all(root()).unwrap();
}

#[test]
fn the_base_diff_uses_the_merge_id_and_reports_tracked_changes() {
    for (tracked, basis) in [(false, "main...HEAD"), (true, "main...HEAD plus uncommitted changes")] {
        let vcs = checkout();
        let base = vcs.revision(root()).unwrap();
        commit(&vcs);
        if tracked { stage_edits(&vcs); }
        let set = changed_files(&vcs, root(), Some("main")).unwrap();
        assert_eq!(set.basis, basis);
        assert_eq!(*vcs.asked.borrow(), vec![ChangesSince::Revision(base)]);
    }
}

#[test]
fn dirty_without_base_uses_head_object_id() {
    let vcs = checkout();
    let head = vcs.revision(root()).unwrap();
    stage_edits(&vcs);
    let set = changed_files(&vcs, root(), None).unwrap();
    assert_eq!(set.basis, "working tree vs HEAD");
    assert_eq!(set.files.len(), 4);
    assert_eq!(*vcs.asked.borrow(), vec![ChangesSince::Revision(head)]);
}

#[test]
fn clean_without_base_uses_last_revision_even_when_empty() {
    for expected_count in [4, 0] {
        let vcs = checkout();
        if expected_count != 0 { stage_edits(&vcs); }
        let head = commit(&vcs);
        let set = changed_files(&vcs, root(), None).unwrap();
        assert_eq!(set.basis, "HEAD~1...HEAD");
        assert_eq!(set.files.len(), expected_count);
        assert_eq!(*vcs.asked.borrow(), vec![ChangesSince::Revision(head), ChangesSince::LastRevision]);
    }
}

#[path = "changed_files_unavailable.rs"]
mod unavailable;
