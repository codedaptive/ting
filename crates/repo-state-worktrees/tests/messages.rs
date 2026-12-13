use repo_state_worktrees::{worktree_mismatch_notice, worktree_mismatch_warning, WorktreeIndexMismatch};
use shared::PROGRAM_NAME;

fn borrowed() -> WorktreeIndexMismatch {
    WorktreeIndexMismatch {
        worktree_root: "/r/wt".into(),
        index_root: "/r".into(),
    }
}

#[test]
fn warning_names_both_trees_and_the_fix() {
    assert_eq!(
        worktree_mismatch_warning(&borrowed()),
        format!(
            "This Ting index belongs to a different git working tree.\n  Running in: /r/wt\n  Index from: /r\n\
             Results reflect that tree's code (often a different branch), not this worktree — symbols changed only here \
             are missing. Run \"{PROGRAM_NAME} init -i\" in this worktree for a worktree-local index."
        )
    );
}

#[test]
fn notice_names_both_trees_and_the_fix_on_one_line() {
    assert_eq!(
        worktree_mismatch_notice(&borrowed()),
        format!(
            "⚠ Ting results below come from a different git worktree (/r), not where you're working (/r/wt) — they may \
             reflect another branch, and symbols changed only here are missing. Run \"{PROGRAM_NAME} init -i\" here for a \
             worktree-local index."
        )
    );
}
