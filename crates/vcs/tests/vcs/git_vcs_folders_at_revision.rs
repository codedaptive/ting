// codechi:test rit
use std::fs;

use shared::test_repo::{init_repo, TempDir};
use vcs::{folders_at_revision, GitVcs, Revision, Vcs};

use crate::git_fixture::commit_all;

#[test]
fn folders_follow_the_revision_not_the_working_tree() {
    let tmp = TempDir::new("vcs-folders-at-revision");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    let old = vcs.revision(&repo).unwrap();
    fs::remove_file(repo.join("src/deep/sub/leaf.ts")).unwrap();
    fs::remove_dir(repo.join("src/deep/sub")).unwrap();
    fs::write(repo.join("src/lib.rs"), "").unwrap();
    fs::write(repo.join("src/main.rs"), "").unwrap();
    let new = Revision(commit_all(&repo, "replace leaf"));
    for (revision, expected) in [
        (old, vec!["src", "src/deep", "src/deep/sub"]),
        (new, vec!["src"]),
    ] {
        assert_eq!(
            folders_at_revision(&vcs, &repo, &revision).unwrap(),
            expected.into_iter().map(String::from).collect(),
            "{revision:?}"
        );
    }
}
