// codechi:test rit
use std::path::Path;

use super::git_state_test_support::{git, store};
use super::{begin_git_index_state, GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY};

const ROOT: &str = "/r";

#[test]
fn rit_a_full_write_snapshots_head_and_git_status_and_owes_the_clear() {
    let (_dir, store) = store("begin-full");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let git = git("head1", Some(&["new.rs"]));
    let snapshot = begin_git_index_state(&store, &git, Path::new(ROOT), true, false, 2).unwrap();
    let expected =
        GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec!["new.rs".into()]), clear: true };
    assert_eq!(snapshot, expected);
}

#[test]
fn rit_a_partial_write_keeps_the_stamp_and_stores_the_prior_set_with_git_status_first() {
    let (_dir, store) = store("begin-partial");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let git = git("head1", Some(&["new.rs", "kept.rs"]));
    let snapshot = begin_git_index_state(&store, &git, Path::new(ROOT), false, false, 2).unwrap();
    assert_eq!(snapshot.dirty, Some(vec!["kept.rs".into(), "new.rs".into()]));
    assert!(!snapshot.clear);
    assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), Some("old"));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["kept.rs","new.rs"]}"#)
    );
}

#[test]
fn rit_partial_write_at_another_head_remembers_committed_paths_after_status() {
    use ::repo_state::{ChangeKind, ChangedPath};

    let (_dir, store) = store("begin-partial-diff");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let mut git = git("head1", Some(&["new.rs"]));
    git.changed_between = Box::new(|_, from, to| {
        assert_eq!((from.0.as_str(), to.0.as_str()), ("old", "head1"));
        Ok(vec![ChangedPath { path: "moved.rs".into(), kind: ChangeKind::Changed }])
    });
    begin_git_index_state(&store, &git, Path::new(ROOT), false, false, 2).unwrap();
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["kept.rs","new.rs","moved.rs"]}"#)
    );
}

#[test]
fn rit_partial_write_at_another_head_whose_diff_fails_trusts_no_set_and_owes_the_clear() {
    use ::repo_state::VcsError;

    let (_dir, store) = store("begin-partial-diff-fails");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let mut git = git("head1", Some(&["new.rs"]));
    git.changed_between = Box::new(|_, _, _| Err(VcsError::Unavailable));
    let snapshot = begin_git_index_state(&store, &git, Path::new(ROOT), false, false, 2).unwrap();
    assert_eq!((snapshot.dirty, snapshot.clear), (None, true));
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["kept.rs"]}"#)
    );
}

#[test]
fn rit_partial_write_in_a_folder_of_the_repository_keeps_committed_paths_relative_to_the_folder() {
    use ::repo_state::{ChangeKind, ChangedPath};

    let (_dir, store) = store("begin-partial-folder");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let mut git = git("head1", Some(&["new.rs"]));
    git.working_copy_root = Box::new(|_| Ok("/r".into()));
    git.changed_between = Box::new(|_, _, _| {
        Ok(["sub/moved.rs", "other/away.rs"]
            .into_iter()
            .map(|path| ChangedPath { path: path.into(), kind: ChangeKind::Changed })
            .collect())
    });
    begin_git_index_state(&store, &git, Path::new("/r/sub"), false, false, 2).unwrap();
    assert_eq!(
        store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(),
        Some(r#"{"commit":"old","paths":["kept.rs","new.rs","moved.rs"]}"#)
    );
}

#[test]
fn rit_outside_git_the_snapshot_has_no_dirty_set() {
    let (_dir, store) = store("begin-no-git");
    let snapshot = begin_git_index_state(&store, &git("h", None), Path::new(ROOT), true, false, 2).unwrap();
    assert_eq!(snapshot, GitIndexSnapshot { head: String::new(), stamp: String::new(), dirty: None, clear: false });
}

mod integration {
    use super::*;

    #[test]
    fn rit_every_start_but_a_trusted_partial_one_writes_nothing_and_owes_a_clear_of_a_stored_value() {
        const KEPT: &[&str] = &["kept.rs"];
        const TRUSTED: &str = r#"{"commit":"old","paths":["kept.rs"]}"#;
        // (case, stored commit, stored dirty set, git answers, full, resumes a job cut short, clear)
        #[rustfmt::skip]
        let rows: [(&str, Option<&str>, Option<&str>, bool, bool, bool, bool); 7] = [
            ("full write over a recorded commit", Some("old"), Some(TRUSTED), true, true, false, true),
            ("partial write without a trusted set over a recorded commit", Some("old"), None, true, false, false, true),
            ("partial write while git cannot answer", Some("old"), Some(TRUSTED), false, false, false, true),
            ("partial write resuming a job cut short: the stored set not trusted", Some("old"), Some(TRUSTED), true, false, true, true),
            ("no commit but a stored set", Some(""), Some(TRUSTED), true, true, false, true),
            ("both keys never written", None, None, false, true, false, false),
            ("both keys already empty", Some(""), Some(""), true, false, false, false),
        ];
        for (case, commit, held, answers, full, resumes, clear) in rows {
            let (_dir, store) = store("begin-clear");
            for (key, value) in [(INDEXED_AT_COMMIT_KEY, commit), (INDEXED_DIRTY_PATHS_KEY, held)] {
                if let Some(value) = value {
                    store.set_metadata(key, value, 1).unwrap();
                }
            }
            let snapshot = begin_git_index_state(&store, &git("head1", answers.then_some(KEPT)), Path::new(ROOT), full, resumes, 2).unwrap();
            assert_eq!(snapshot.clear, clear, "{case}");
            assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), commit, "{case}: nothing written");
            assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(), held, "{case}: nothing written");
        }
    }
}
