//! Fixtures for the git state tests: a store and a fake version-control system.

use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::git::temp_dir;
use ::repo_state::git::test_dir::TestDir;
use ::repo_state::{Revision, VcsError};
use ::store::Store;
use index_git::*;
use std::path::Path;

fn store(name: &str) -> (TestDir, Store) {
    let dir = temp_dir(name);
    let store = Store::open_writer(&dir.join("index.db")).unwrap();
    (dir, store)
}

fn git(head: &'static str, paths: Option<&'static [&'static str]>) -> FakeVcs {
    FakeVcs {
        revision: Box::new(move |_| paths.map(|_| Revision(head.into())).ok_or(VcsError::Unavailable)),
        dirty_paths: Box::new(move |_| {
            paths.map(|paths| paths.iter().map(|path| (*path).to_string()).collect()).ok_or(VcsError::Unavailable)
        }),
        ..FakeVcs::default()
    }
}

const ROOT: &str = "/r";

#[test]
fn only_a_partial_write_carries_forward_the_prior_dirty_paths() {
    let (_dir, store) = store("begin-full");
    store.set_metadata(INDEXED_AT_COMMIT_KEY, "old", 1).unwrap();
    store.set_metadata(INDEXED_DIRTY_PATHS_KEY, r#"{"commit":"old","paths":["kept.rs"]}"#, 1).unwrap();
    let full = git("head1", Some(&["new.rs"]));
    let snapshot = begin_git_index_state(&store, &full, Path::new(ROOT), true, false, 2).unwrap();
    let expected =
        GitIndexSnapshot { head: "head1".into(), stamp: "old".into(), dirty: Some(vec!["new.rs".into()]), clear: true };
    assert_eq!(snapshot, expected);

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
fn every_start_but_a_trusted_partial_one_writes_nothing_and_owes_a_clear_of_a_stored_value() {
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
        let snapshot =
            begin_git_index_state(&store, &git("head1", answers.then_some(KEPT)), Path::new(ROOT), full, resumes, 2)
                .unwrap();
        assert_eq!(snapshot.clear, clear, "{case}");
        assert_eq!(store.metadata(INDEXED_AT_COMMIT_KEY).unwrap().as_deref(), commit, "{case}: nothing written");
        assert_eq!(store.metadata(INDEXED_DIRTY_PATHS_KEY).unwrap().as_deref(), held, "{case}: nothing written");
    }
}

#[path = "support/finish.rs"]
mod finish;

#[test]
fn rit_nothing_stored_another_commit_or_a_bad_value_is_not_trusted() {
    let (_dir, store) = store("dirty-untrusted");
    assert_eq!(indexed_dirty_paths(&store, "abc").unwrap(), None);
    for state in [
        "",
        "null",
        r#"{"commit":"other","paths":[]}"#,
        r#"{"commit":"abc"}"#,
        r#"{"commit":"abc","paths":[""]}"#,
        r#"{"commit":"abc","paths":["/etc/passwd"]}"#,
        r#"{"commit":"abc","paths":["a/../../b"]}"#,
        r#"{"commit":"abc","paths":[3]}"#,
    ] {
        store.set_metadata(INDEXED_DIRTY_PATHS_KEY, state, 1).unwrap();
        assert_eq!(indexed_dirty_paths(&store, "abc").unwrap(), None, "{state}");
    }
}
