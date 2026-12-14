use graph_data::{worktree_mismatch_notice, WorktreeIndexMismatch};

fn borrowed() -> WorktreeIndexMismatch {
    WorktreeIndexMismatch {
        worktree_root: "/r/wt".into(),
        index_root: "/r".into(),
    }
}

#[test]
fn notice_names_both_trees_and_the_fix_on_one_line() {
    assert_eq!(
        worktree_mismatch_notice(&borrowed(), "ccting"),
        format!(
            "⚠ Ting results below come from a different git worktree (/r), not where you're working (/r/wt) — they may \
             reflect another branch, and symbols changed only here are missing. Run \"ccting init -i\" here for a \
             worktree-local index."
        )
    );
}
