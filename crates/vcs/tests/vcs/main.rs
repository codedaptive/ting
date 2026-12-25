//! Integration tests against real git: each runs a real process (rule 11). shared's
//! `git_common_dir` against real repositories, and `GitVcs` against real git in temp
//! repositories: every `Vcs` question (`uncommitted_paths` hashing through stdin) plus `hooks_dir`
//! (`git_vcs_*`, with `git_fixture`).

mod git_fixture;
mod git_vcs_changes;
mod git_vcs_file_at_revision;
mod git_vcs_folders_at_revision;
mod git_vcs_history;
mod git_vcs_listing;
mod git_vcs_skip_worktree;
mod git_vcs_uncommitted_paths;
mod git_vcs_worktrees;
mod shared_git_common_dir;
