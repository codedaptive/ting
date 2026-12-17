// codechi:test zit
use std::path::Path;

use super::git_state_test_support::git;
use super::{finish_git_index_state, GitIndexSnapshot};

fn snapshot(dirty: Option<&[&str]>, (stamp, clear): (&str, bool)) -> GitIndexSnapshot {
    let dirty = dirty.map(|d| d.iter().map(|p| p.to_string()).collect());
    GitIndexSnapshot { head: "head1".into(), stamp: stamp.into(), dirty, clear }
}

#[test]
fn finish_git_index_state_returns_the_dirty_set_then_a_full_writes_commit() {
    let failed = ["failed.rs".to_string()];
    // (row, git's dirty paths, the snapshot's dirty set, its (stamp, clear), full, retries, the pairs)
    type Paths = Option<&'static [&'static str]>;
    type Pairs<'a> = &'a [(&'a str, &'a str)];
    type Row<'a> = (&'a str, Paths, Option<&'a [&'a str]>, (&'a str, bool), bool, &'a [String], Pairs<'a>);
    let rows: [Row; 7] = [
        (
            "a full write: the sorted union under HEAD, then HEAD",
            Some(&["z.rs", "b.rs"]),
            Some(&["b.rs", "a.rs"]),
            ("old", false),
            true,
            &failed,
            &[
                ("indexed_dirty_paths", r#"{"commit":"head1","paths":["a.rs","b.rs","failed.rs","z.rs"]}"#),
                ("indexed_at_commit", "head1"),
            ],
        ),
        (
            "a full write that clears: the set under HEAD, then HEAD",
            Some(&[]),
            Some(&["a.rs"]),
            ("old", true),
            true,
            &[],
            &[("indexed_dirty_paths", r#"{"commit":"head1","paths":["a.rs"]}"#), ("indexed_at_commit", "head1")],
        ),
        (
            "a partial write: the set under the stamp it started with, no commit",
            Some(&[]),
            Some(&["a.rs"]),
            ("old", false),
            false,
            &[],
            &[("indexed_dirty_paths", r#"{"commit":"old","paths":["a.rs"]}"#)],
        ),
        (
            "a partial write that empties a stamp: nothing, the set could never be read",
            Some(&[]),
            Some(&["a.rs"]),
            ("old", true),
            false,
            &[],
            &[],
        ),
        (
            "a partial write that clears with no stamp: the set under the empty commit",
            Some(&[]),
            Some(&["a.rs"]),
            ("", true),
            false,
            &[],
            &[("indexed_dirty_paths", r#"{"commit":"","paths":["a.rs"]}"#)],
        ),
        ("no dirty set: nothing", Some(&[]), None, ("old", false), true, &[], &[]),
        ("git cannot answer: nothing", None, Some(&["a.rs"]), ("old", false), true, &[], &[]),
    ];
    for (row, now, dirty, stamp_clear, full, retries, expected) in rows {
        let snapshot = snapshot(dirty, stamp_clear);
        let pairs = finish_git_index_state(&git("h", now), Path::new("/r"), &snapshot, full, retries);
        let pairs: Vec<(&str, &str)> = pairs.iter().map(|(key, value)| (*key, value.as_str())).collect();
        assert_eq!(pairs, expected, "{row}");
    }
}
