//! `overlay_changes` against a fake VCS: the paths it reports for a diff, the dirty paths and the held set.

use std::path::Path;
use index_overlay::overlay_changes;
use vcs_fake::Repository;
use vcs_steps::Step;
use ccvcslib::{ChangeKind, Revision, Vcs, VcsError};
use watcher_bursts::ChangeSet;

fn root() -> &'static Path { Path::new("/repo/sub") }

fn fake(diff: &[(&str, ChangeKind)], dirty: &[&str]) -> (Repository, Revision, Revision) {
    let vcs = Repository::default();
    vcs.make_repository(root()).unwrap();
    for (path, kind) in diff {
        if *kind != ChangeKind::Added { vcs.apply(root(), Step::Write(path, "old")).unwrap(); }
    }
    vcs.stage_all(root()).unwrap();
    let base = vcs.commit_index(root(), "a", "a@b", "base").unwrap();
    for (path, kind) in diff {
        let step = if *kind == ChangeKind::Deleted { Step::Remove(path) } else { Step::Write(path, "new") };
        vcs.apply(root(), step).unwrap();
    }
    vcs.stage_all(root()).unwrap();
    let head = vcs.commit_index(root(), "a", "a@b", "head").unwrap();
    for path in dirty { vcs.apply(root(), Step::Write(path, "dirty")).unwrap(); }
    vcs.calls.borrow_mut().clear();
    (vcs, base, head)
}

fn changes(vcs: &Repository, base: &Revision, held: &[&str]) -> Result<ChangeSet, VcsError> {
    overlay_changes(vcs, root(), base, &|p| held.contains(&p))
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
            let (vcs, base, _) = fake(diff, dirty);
            assert_eq!(changes(&vcs, &base, held), Ok(ChangeSet {
                added: vec![], changed: strings(changed), removed: strings(removed), full_rescan: false,
            }));
        });
    }

    cases.check_now("revision_error_is_returned_unchanged", || {
        let (vcs, base, _) = fake(&[], &[]);
        vcs.apply(root(), Step::Fail("revision", VcsError::Failed("revision failed".into()))).unwrap();
        assert_eq!(changes(&vcs, &base, &[]), Err(VcsError::Failed("revision failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![("revision", Path::new("/repo/sub").to_path_buf())]);
    });

    cases.check_now("changed_between_error_is_returned_unchanged", || {
        let (vcs, base, _) = fake(&[], &[]);
        vcs.apply(root(), Step::Fail("changed_between", VcsError::Failed("diff failed".into()))).unwrap();
        assert_eq!(changes(&vcs, &base, &[]), Err(VcsError::Failed("diff failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![
            ("revision", Path::new("/repo/sub").to_path_buf()),
            ("changed_between", Path::new("/repo/sub").to_path_buf()),
        ]);
    });

    cases.check_now("dirty_paths_error_is_returned_unchanged", || {
        let (vcs, base, _) = fake(&[], &[]);
        vcs.apply(root(), Step::Fail("dirty_paths", VcsError::Failed("dirty failed".into()))).unwrap();
        assert_eq!(changes(&vcs, &base, &[]), Err(VcsError::Failed("dirty failed".into())));
        assert_eq!(*vcs.calls.borrow(), vec![
            ("revision", Path::new("/repo/sub").to_path_buf()),
            ("changed_between", Path::new("/repo/sub").to_path_buf()),
            ("dirty_paths", Path::new("/repo/sub").to_path_buf()),
        ]);
    });

    cases.check_now("diff_receives_folder_base_and_returned_head_in_order", || {
        let (vcs, base, head) = fake(&[], &[]);
        assert_eq!(changes(&vcs, &base, &[]), Ok(ChangeSet {
            added: vec![], changed: vec![], removed: vec![], full_rescan: false,
        }));
        assert_eq!(*vcs.comparisons.borrow(), [(root().to_path_buf(), base, head)]);
        assert_eq!(*vcs.calls.borrow(), vec![
            ("revision", Path::new("/repo/sub").to_path_buf()),
            ("changed_between", Path::new("/repo/sub").to_path_buf()),
            ("dirty_paths", Path::new("/repo/sub").to_path_buf()),
        ]);
    });
}
