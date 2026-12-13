use repo_state_git::{GitCommitDistance, GitVcs, GitWorktrees, Vcs};
use shared::test_repo::{add_worktree, git, init_repo, TempDir};

#[test]
fn worktrees_and_distance() {
    let tmp = TempDir::new("worktree-contract");
    let main = init_repo(&tmp.join("main"));
    let linked = tmp.join("linked");
    add_worktree(&main, &linked);
    git(&linked, &["commit", "--allow-empty", "-m", "ahead"]);
    let vcs = GitVcs::default();
    let first = vcs.revision(&main).unwrap().0;
    let next = vcs.revision(&linked).unwrap().0;
    let distance = GitCommitDistance {
        vcs: &vcs,
        dir: linked.join("missing"),
    };
    repo_contract::distance(&distance, &first, &next);
    repo_contract::worktrees(&GitWorktrees(&vcs), &tmp.path, &first, &next);
}
