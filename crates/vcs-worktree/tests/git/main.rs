//! Checks the public Git queries against temporary repositories.

#[path = "../../../vcs/tests/support/git_fixture.rs"]
mod git_fixture;
mod listing;
mod excludes;
mod worktrees;
mod skip_worktree;
mod uncommitted;
mod path_bytes;
