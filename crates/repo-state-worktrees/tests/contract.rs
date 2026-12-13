use repo_state_git::GitVcs;
use repo_state_worktrees::GitLayout;
use shared::test_repo::{add_worktree, init_repo, TempDir};

#[test]
fn layout() {
    let tmp = TempDir::new("layout-contract");
    let main = init_repo(&tmp.join("main"));
    add_worktree(&main, &tmp.join("linked"));
    init_repo(&main.join("inner"));
    repo_contract::layout(&GitLayout(&GitVcs::default()), &tmp.path);
}
