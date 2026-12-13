use std::path::{Path, PathBuf};

use vcs_fake::Repository;
use ccvcslib::{Revision, Vcs};
use repo_state_git::{pick_nearest_indexed_sibling, SiblingIndex};

fn history(count: usize) -> (Repository, Vec<Revision>) {
    let repo = Repository::default();
    let root = Path::new("/r/new");
    repo.make_repository(root).unwrap();
    let revisions = (0..count).map(|_| repo.commit_index(root, "a", "a@b", "next").unwrap()).collect();
    (repo, revisions)
}

fn entry(path: &str, commit: Option<&Revision>, indexed: bool) -> SiblingIndex {
    SiblingIndex {
        worktree: PathBuf::from(path),
        commit: commit.cloned(),
        indexed,
    }
}

#[test]
fn picks_the_indexed_sibling_fewest_commits_away() {
    let (table, revisions) = history(10);
    let siblings = [
        entry("/r/new", Some(&revisions[0]), false),
        entry("/r/far", Some(&revisions[9]), true),
        entry("/r/near", Some(&revisions[1]), true),
        entry("/r/nearest-unindexed", Some(&revisions[0]), false),
    ];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/near"))
    );
}

#[test]
fn an_unknown_distance_sorts_last_and_ties_go_to_the_path() {
    let (table, revisions) = history(3);
    let unknown = Revision("unknown".into());
    let siblings = [
        entry("/r/new", Some(&revisions[0]), false),
        entry("/r/0-unknown", Some(&unknown), true),
        entry("/r/b", Some(&revisions[2]), true),
        entry("/r/a", Some(&revisions[2]), true),
    ];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/a"))
    );
    let only_unknown = [
        entry("/r/new", Some(&revisions[0]), false),
        entry("/r/z", Some(&unknown), true),
        entry("/r/y", None, true),
    ];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &only_unknown, &table),
        Some(PathBuf::from("/r/y"))
    );
}

#[test]
fn never_itself_and_none_without_an_indexed_sibling() {
    let (table, revisions) = history(3);
    let siblings = [entry("/r/new", Some(&revisions[0]), true), entry("/r/other", Some(&revisions[1]), false)];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        None
    );
    // Without its own commit (a worktree git did not list) every distance is unknown: the path decides.
    let siblings = [entry("/r/b", Some(&revisions[1]), true), entry("/r/a", Some(&revisions[2]), true)];
    assert_eq!(
        pick_nearest_indexed_sibling(Path::new("/r/new"), &siblings, &table),
        Some(PathBuf::from("/r/a"))
    );
}
