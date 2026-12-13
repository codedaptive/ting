//! `overlay_changes` against a fake VCS: the paths it reports for a diff, the dirty paths and the held set.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use ::index_overlay::overlay_changes;
use ::repo_state_git::git::fake_vcs::FakeVcs;
use ::repo_state_git::{ChangeKind, ChangedPath, Revision, VcsError};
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

/// Diff, dirty and held inputs, then the changed and removed paths in report order.
type Paths<'a> = (&'a str, &'a [(&'a str, ChangeKind)], &'a [&'a str], &'a [&'a str], &'a [&'a str], &'a [&'a str]);

pub(crate) fn cases(cases: &mut crate::Cases) {
    use ChangeKind::{Added, Changed, Deleted};
    let rows: &[Paths] = &[
        ("modified_in_diff_and_held_is_changed", &[("modified.rs", Changed)], &[], &["modified.rs"], &["modified.rs"], &[]),
        ("added_in_diff_and_held_is_changed", &[("added.rs", Added)], &[], &["added.rs"], &["added.rs"], &[]),
        ("deleted_in_diff_and_not_held_is_removed", &[("deleted.rs", Deleted)], &[], &[], &[], &["deleted.rs"]),
        ("deleted_uncommitted_path_is_removed", &[], &["deleted.rs"], &[], &[], &["deleted.rs"]),
        ("untracked_held_path_is_changed", &[], &["untracked.rs"], &["untracked.rs"], &["untracked.rs"], &[]),
        ("committed_rename_removes_old_and_changes_new", &[("old.rs", Deleted), ("new.rs", Added)],
            &[], &["new.rs"], &["new.rs"], &["old.rs"]),
        ("sparse_absent_modified_path_is_left_out", &[("sparse.rs", Changed)], &[], &[], &[], &[]),
        ("path_in_diff_and_dirty_appears_once", &[("both.rs", Changed)], &["both.rs"], &["both.rs"], &["both.rs"], &[]),
        ("mixed_paths_are_sorted_and_deduplicated_without_added_or_rescan",
            &[("z-changed", Changed), ("z-removed", Deleted), ("a-changed", Added), ("a-removed", Deleted),
              ("z-changed", Changed), ("z-removed", Deleted)],
            &["z-changed", "a-removed", "m-changed", "m-removed"], &["z-changed", "a-changed", "m-changed"],
            &["a-changed", "m-changed", "z-changed"], &["a-removed", "m-removed", "z-removed"]),
        ("held_path_takes_precedence_over_diff_deletion", &[("restored.rs", Deleted)], &["restored.rs"],
            &["restored.rs"], &["restored.rs"], &[]),
        ("uncommitted_rename_removes_old_and_changes_new", &[], &["old.rs", "new.rs"], &["new.rs"], &["new.rs"], &["old.rs"]),
        ("sparse_absent_added_path_is_left_out", &[("sparse-added.rs", Added)], &[], &[], &[], &[]),
    ];
    let strings = |paths: &[&str]| paths.iter().map(|s| s.to_string()).collect();
    for &(name, diff, dirty, held, changed, removed) in rows {
        cases.check_now(name, || {
            let vcs = fake(diff.iter().map(|(file, kind)| path(file, kind.clone())).collect(), strings(dirty));
            assert_eq!(changes(&vcs, held), Ok(ChangeSet {
                added: vec![], changed: strings(changed), removed: strings(removed), full_rescan: false,
            }));
        });
    }

    cases.check_now("revision_error_is_returned_unchanged", || {
        let vcs = FakeVcs { revision: Box::new(|_| Err(VcsError::Failed("revision failed".into()))), ..fake(vec![], vec![]) };
        assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("revision failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![("revision", Path::new("/repo/sub").to_path_buf())]);
    });

    cases.check_now("changed_between_error_is_returned_unchanged", || {
        let vcs = FakeVcs {
            changed_between: Box::new(|_, _, _| Err(VcsError::Failed("diff failed".into()))),
            ..fake(vec![], vec![])
        };
        assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("diff failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![
            ("revision", Path::new("/repo/sub").to_path_buf()),
            ("changed_between", Path::new("/repo/sub").to_path_buf()),
        ]);
    });

    cases.check_now("dirty_paths_error_is_returned_unchanged", || {
        let vcs = FakeVcs { dirty_paths: Box::new(|_| Err(VcsError::Failed("dirty failed".into()))), ..fake(vec![], vec![]) };
        assert_eq!(changes(&vcs, &[]), Err(VcsError::Failed("dirty failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![
            ("revision", Path::new("/repo/sub").to_path_buf()),
            ("changed_between", Path::new("/repo/sub").to_path_buf()),
            ("dirty_paths", Path::new("/repo/sub").to_path_buf()),
        ]);
    });

    cases.check_now("diff_receives_folder_base_and_returned_head_in_order", || {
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
    });
}
