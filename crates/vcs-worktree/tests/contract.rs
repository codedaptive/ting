use shared::test_repo::{git, init_repo, TempDir};
use std::fs;
use vcs_worktree::{GitVcs, GitWorkingTree};

#[test]
fn working_tree() {
    let tmp = TempDir::new("tree-contract");
    let main = init_repo(&tmp.join("main"));
    let vcs = &GitVcs::default();
    let tree = GitWorkingTree { vcs, dir: &main };
    repo_contract::outside_tree(&GitWorkingTree { vcs, dir: &tmp.path });
    repo_contract::clean_tree(&tree, &main);
    fs::write(main.join(".git/test-repo-excludes"), "build/\n").unwrap();
    fs::create_dir(main.join("build")).unwrap();
    fs::write(main.join("build/a"), "ignored").unwrap();
    fs::write(main.join("new.ts"), "new").unwrap();
    fs::remove_file(main.join("README.md")).unwrap();
    repo_contract::dirty_tree(&tree);
    git(&main, &["update-index", "--skip-worktree", "src/deep/sub/leaf.ts"]);
    fs::remove_file(main.join("src/deep/sub/leaf.ts")).unwrap();
    repo_contract::sparse_tree(&tree);
}

#[test]
fn other_checkouts() {
    let tmp = TempDir::new("other-contract");
    let main = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    shared::test_repo::add_worktree(&main, &linked);
    let vcs = &GitVcs::default();
    repo_contract::linked_tree(&GitWorkingTree { vcs, dir: &linked }, &main);
    let nested = init_repo(&main.join("nested"));
    git(&main, &["add", "nested"]);
    git(&main, &["commit", "-qm", "record gitlink"]);
    git(&nested, &["commit", "--allow-empty", "-qm", "advance"]);
    repo_contract::nested_tree(&GitWorkingTree { vcs, dir: &main });
}
