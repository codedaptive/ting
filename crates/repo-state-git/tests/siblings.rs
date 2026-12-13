use std::collections::HashMap;
use std::path::{Path, PathBuf};

use repo_state_git::{pick_nearest_indexed_sibling, CommitDistance, SiblingIndex};

/// Distances from a table keyed by the other commit; a missing key cannot be computed.
struct Table(HashMap<&'static str, u64>);

impl CommitDistance for Table {
    fn distance(&self, _own: &str, other: &str) -> Option<u64> {
        self.0.get(other).copied()
    }
}

fn entry(path: &str, commit: Option<&str>, indexed: bool) -> SiblingIndex {
    SiblingIndex {
        worktree: PathBuf::from(path),
        commit: commit.map(String::from),
        indexed,
    }
}

#[test]
fn picks_the_indexed_sibling_fewest_commits_away() {
    let siblings = [
        entry("/r/new", Some("c0"), false),
        entry("/r/far", Some("c9"), true),
        entry("/r/near", Some("c1"), true),
        entry("/r/nearest-unindexed", Some("c0x"), false),
    ];
    let table = Table(HashMap::from([("c9", 9), ("c1", 1), ("c0x", 0)]));
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/near"))
    );
}

#[test]
fn an_unknown_distance_sorts_last_and_ties_go_to_the_path() {
    let siblings = [
        entry("/r/new", Some("c0"), false),
        entry("/r/0-unknown", Some("cx"), true),
        entry("/r/b", Some("c2"), true),
        entry("/r/a", Some("c2"), true),
    ];
    let table = Table(HashMap::from([("c2", 2)]));
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/a"))
    );
    let only_unknown = [
        entry("/r/new", Some("c0"), false),
        entry("/r/z", Some("cx"), true),
        entry("/r/y", None, true),
    ];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &only_unknown, &table),
        Some(PathBuf::from("/r/y"))
    );
}

#[test]
fn never_itself_and_none_without_an_indexed_sibling() {
    let table = Table(HashMap::new());
    let siblings = [entry("/r/new", Some("c0"), true), entry("/r/other", Some("c1"), false)];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        None
    );
    // Without its own commit (a worktree git did not list) every distance is unknown: the path decides.
    let siblings = [entry("/r/b", Some("c1"), true), entry("/r/a", Some("c2"), true)];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/a"))
    );
}
