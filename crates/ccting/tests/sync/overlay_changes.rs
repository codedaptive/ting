// codechi:test rit
//! `overlay_changes` against a fake VCS: the paths it reports for a diff, the dirty paths and the held set.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use ::index::overlay::overlay_changes;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{ChangeKind, ChangedPath, Revision, VcsError};
use ::watcher::ChangeSet;

fn fake(diff: Vec<ChangedPath>, dirty: Vec<String>) -> FakeVcs {
    FakeVcs {
        revision: Box::new(|_| Ok(Revision("head".into()))),
        changed_between: Box::new(move |_, _, _| Ok(diff.clone())),
        dirty_paths: Box::new(move |_| Ok(dirty.clone())),
        ..FakeVcs::default()
    }
}

fn path(name: &str, kind: ChangeKind) -> ChangedPath {
    ChangedPath { path: name.into(), kind }
}

fn changes(vcs: &FakeVcs, held: &[&str]) -> Result<ChangeSet, VcsError> {
    overlay_changes(vcs, Path::new("/repo/sub"), &Revision("base".into()), &|p| held.contains(&p))
}

#[test]
fn modified_in_diff_and_held_is_changed() {
    let vcs = fake(vec![path("modified.rs", ChangeKind::Changed)], vec![]);
    assert_eq!(changes(&vcs, &["modified.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["modified.rs".into()], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn added_in_diff_and_held_is_changed() {
    let vcs = fake(vec![path("added.rs", ChangeKind::Added)], vec![]);
    assert_eq!(changes(&vcs, &["added.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["added.rs".into()], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn deleted_in_diff_and_not_held_is_removed() {
    let vcs = fake(vec![path("deleted.rs", ChangeKind::Deleted)], vec![]);
    assert_eq!(changes(&vcs, &[]), Ok(ChangeSet {
        added: vec![], changed: vec![], removed: vec!["deleted.rs".into()], full_rescan: false,
    }));
}

#[test]
fn deleted_uncommitted_path_is_removed() {
    let vcs = fake(vec![], vec!["deleted.rs".into()]);
    assert_eq!(changes(&vcs, &[]), Ok(ChangeSet {
        added: vec![], changed: vec![], removed: vec!["deleted.rs".into()], full_rescan: false,
    }));
}

#[test]
fn untracked_held_path_is_changed() {
    let vcs = fake(vec![], vec!["untracked.rs".into()]);
    assert_eq!(changes(&vcs, &["untracked.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["untracked.rs".into()], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn committed_rename_removes_old_and_changes_new() {
    let vcs = fake(vec![path("old.rs", ChangeKind::Deleted), path("new.rs", ChangeKind::Added)], vec![]);
    assert_eq!(changes(&vcs, &["new.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["new.rs".into()], removed: vec!["old.rs".into()], full_rescan: false,
    }));
}

#[test]
fn sparse_absent_modified_path_is_left_out() {
    let vcs = fake(vec![path("sparse.rs", ChangeKind::Changed)], vec![]);
    assert_eq!(changes(&vcs, &[]), Ok(ChangeSet {
        added: vec![], changed: vec![], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn path_in_diff_and_dirty_appears_once() {
    let vcs = fake(vec![path("both.rs", ChangeKind::Changed)], vec!["both.rs".into()]);
    assert_eq!(changes(&vcs, &["both.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["both.rs".into()], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn revision_error_is_returned_unchanged() {
    let vcs = FakeVcs { revision: Box::new(|_| Err(VcsError::Failed("revision failed".into()))), ..fake(vec![], vec![]) };
    assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("revision failed".into())));
    assert_eq!(*vcs.calls.borrow(), vec![("revision", Path::new("/repo/sub").to_path_buf())]);
}

#[test]
fn changed_between_error_is_returned_unchanged() {
    let vcs = FakeVcs {
        changed_between: Box::new(|_, _, _| Err(VcsError::Failed("diff failed".into()))),
        ..fake(vec![], vec![])
    };
    assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("diff failed".into())));
    assert_eq!(*vcs.calls.borrow(), vec![
        ("revision", Path::new("/repo/sub").to_path_buf()),
        ("changed_between", Path::new("/repo/sub").to_path_buf()),
    ]);
}

#[test]
fn dirty_paths_error_is_returned_unchanged() {
    let vcs = FakeVcs { dirty_paths: Box::new(|_| Err(VcsError::Failed("dirty failed".into()))), ..fake(vec![], vec![]) };
    assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("dirty failed".into())));
    assert_eq!(*vcs.calls.borrow(), vec![
        ("revision", Path::new("/repo/sub").to_path_buf()),
        ("changed_between", Path::new("/repo/sub").to_path_buf()),
        ("dirty_paths", Path::new("/repo/sub").to_path_buf()),
    ]);
}

#[test]
fn diff_receives_folder_base_and_returned_head_in_order() {
    let received = Rc::new(RefCell::new(None));
    let captured = Rc::clone(&received);
    let vcs = FakeVcs {
        revision: Box::new(|_| Ok(Revision("actual-head".into()))),
        changed_between: Box::new(move |folder, base, head| {
            *captured.borrow_mut() = Some((folder.to_path_buf(), base.clone(), head.clone()));
            Ok(vec![])
        }),
        ..fake(vec![], vec![])
    };
    assert_eq!(changes(&vcs, &[]), Ok(ChangeSet {
        added: vec![], changed: vec![], removed: vec![], full_rescan: false,
    }));
    assert_eq!(*received.borrow(), Some((
        Path::new("/repo/sub").to_path_buf(), Revision("base".into()), Revision("actual-head".into()),
    )));
    assert_eq!(*vcs.calls.borrow(), vec![
        ("revision", Path::new("/repo/sub").to_path_buf()),
        ("changed_between", Path::new("/repo/sub").to_path_buf()),
        ("dirty_paths", Path::new("/repo/sub").to_path_buf()),
    ]);
}

#[test]
fn mixed_paths_are_sorted_and_deduplicated_without_added_or_rescan() {
    let vcs = fake(
        vec![path("z-changed", ChangeKind::Changed), path("z-removed", ChangeKind::Deleted),
             path("a-changed", ChangeKind::Added), path("a-removed", ChangeKind::Deleted),
             path("z-changed", ChangeKind::Changed), path("z-removed", ChangeKind::Deleted)],
        vec!["z-changed".into(), "a-removed".into(), "m-changed".into(), "m-removed".into()],
    );
    assert_eq!(changes(&vcs, &["z-changed", "a-changed", "m-changed"]), Ok(ChangeSet {
        added: vec![],
        changed: vec!["a-changed".into(), "m-changed".into(), "z-changed".into()],
        removed: vec!["a-removed".into(), "m-removed".into(), "z-removed".into()],
        full_rescan: false,
    }));
}

#[test]
fn held_path_takes_precedence_over_diff_deletion() {
    let vcs = fake(vec![path("restored.rs", ChangeKind::Deleted)], vec!["restored.rs".into()]);
    assert_eq!(changes(&vcs, &["restored.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["restored.rs".into()], removed: vec![], full_rescan: false,
    }));
}

#[test]
fn uncommitted_rename_removes_old_and_changes_new() {
    let vcs = fake(vec![], vec!["old.rs".into(), "new.rs".into()]);
    assert_eq!(changes(&vcs, &["new.rs"]), Ok(ChangeSet {
        added: vec![], changed: vec!["new.rs".into()], removed: vec!["old.rs".into()], full_rescan: false,
    }));
}

#[test]
fn sparse_absent_added_path_is_left_out() {
    let vcs = fake(vec![path("sparse-added.rs", ChangeKind::Added)], vec![]);
    assert_eq!(changes(&vcs, &[]), Ok(ChangeSet {
        added: vec![], changed: vec![], removed: vec![], full_rescan: false,
    }));
}
