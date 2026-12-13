//! `worktree_mismatch_notice`: the one-line prefix for a tool answer from a borrowed index.

use super::WorktreeIndexMismatch;
use ::shared::PROGRAM_NAME;

/// The fork's `worktreeMismatchNotice` text, except that it names Ting where the fork says CodeGraph and the command
/// it names is `PROGRAM_NAME`'s. One line, because read tools answer inline and the notice rides on the payload the
/// agent is already reading.
pub fn worktree_mismatch_notice(m: &WorktreeIndexMismatch) -> String {
    format!(
        "⚠ Ting results below come from a different git worktree ({}), not where you're working ({}) — they may \
         reflect another branch, and symbols changed only here are missing. Run \"{PROGRAM_NAME} init -i\" here for a \
         worktree-local index.",
        m.index_root.display(),
        m.worktree_root.display()
    )
}
