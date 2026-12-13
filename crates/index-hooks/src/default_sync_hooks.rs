//! `DEFAULT_SYNC_HOOKS`: the hooks installed when none are named.

use crate::git_hook_name::GitHookName;

/// The fork's `DEFAULT_SYNC_HOOKS`: commit, merge (which `git pull` runs) and checkout.
pub const DEFAULT_SYNC_HOOKS: [GitHookName; 3] = [GitHookName::PostCommit, GitHookName::PostMerge, GitHookName::PostCheckout];
