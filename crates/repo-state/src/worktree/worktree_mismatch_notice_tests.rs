// codechi:test zit
use std::path::PathBuf;

use super::{worktree_mismatch_notice, WorktreeIndexMismatch};
use ::shared::PROGRAM_NAME;

#[test]
fn is_one_line_naming_both_trees() {
    let m = WorktreeIndexMismatch { worktree_root: PathBuf::from("/r/wt"), index_root: PathBuf::from("/r") };
    let text = worktree_mismatch_notice(&m);
    assert!(!text.contains('\n'));
    assert!(text.starts_with("⚠ Ting results below come from a different git worktree (/r), not where you're working (/r/wt)"));
    assert!(text.ends_with(&format!("Run \"{PROGRAM_NAME} init -i\" here for a worktree-local index.")), "{text}");
}
