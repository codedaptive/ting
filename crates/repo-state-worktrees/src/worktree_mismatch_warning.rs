//! `worktree_mismatch_warning`: the multi-line text for a borrowed index.

use graph_data::WorktreeIndexMismatch;
use ::shared::PROGRAM_NAME;

/// The fork's `worktreeMismatchWarning` text, except that it names Ting where the fork says CodeGraph and the
/// command it names is `PROGRAM_NAME`'s.
pub fn worktree_mismatch_warning(m: &WorktreeIndexMismatch) -> String {
    format!(
        "This Ting index belongs to a different git working tree.\n  Running in: {}\n  Index from: {}\n\
         Results reflect that tree's code (often a different branch), not this worktree — symbols changed only here \
         are missing. Run \"{PROGRAM_NAME} init -i\" in this worktree for a worktree-local index.",
        m.worktree_root.display(),
        m.index_root.display()
    )
}
