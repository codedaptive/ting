//! The success-shaped answer while an index is building, from the fork's worktree lifecycle.

use std::path::Path;

/// No query has run: point the caller at its built-in tools until this root is ready.
pub fn building_note(root: &Path) -> String {
    format!(
        "Ting is building the index for {}. It is not ready yet; use your built-in tools \
         (Read/Grep/Glob) for this codebase meanwhile, and retry Ting here later; a large \
         repository takes minutes to build.",
        root.display()
    )
}
