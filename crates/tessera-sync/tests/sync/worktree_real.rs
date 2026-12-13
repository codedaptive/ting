//! Worktree awareness against real git: the listing with HEADs, common dirs, a borrowed index, a nested clone, and
//! the nearest indexed sibling by real commit distance.

use std::fs;

use ::repo_state_worktrees::detect_worktree_index_mismatch;
use vcs_worktree::common_dir;
use vcs_worktree::working_copy_root;
use repo_state_git::list_git_worktrees;
use ::repo_state_worktrees::nested_repository_below;
use repo_state_git::pick_nearest_indexed_sibling;

use ccvcslib::GitVcs;
use repo_state_git::SiblingIndex;

use crate::support::{git, temp_tree, write};

mod environment;
use environment::*;

mod siblings;

pub(crate) fn cases(cases: &mut crate::Cases) {
    siblings::cases(cases);
}
