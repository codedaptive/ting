#[path = "../../vcs/tests/support/git_fixture.rs"]
mod git_fixture;

use shared::test_repo::{init_repo, TempDir};
use vcs_history::{GitHistory, GitVcs};

#[test]
fn history() {
    let tmp = TempDir::new("history-contract");
    let main = init_repo(&tmp.join("main"));
    let vcs = &GitVcs::default();
    let repo = GitHistory { vcs, dir: &main };
    repo_contract::initial_history(&repo);
    let first = git_fixture::git_out(&main, &["rev-parse", "HEAD"]);
    std::fs::write(main.join("new.ts"), "new\n").unwrap();
    let next = git_fixture::commit_all(&main, "add new");
    repo_contract::history(&repo, &first, &next);
    repo_contract::outside_history(&GitHistory { vcs, dir: &tmp.path });
}
