//! The session's admission check of the index a call would be answered from.

use super::is_inside_anchor;
use root_api::RepoAnchor;
use std::path::Path;

/// None when the index rooted at `index_root` belongs to the anchor's repository; otherwise the guidance to
/// answer with. A `projectPath` inside the anchor can still lead to an index outside it (index discovery walks
/// up past the repository, to an `outer/.ccting` that indexes `outer/repo`), and answering from that graph
/// would show code the session does not cover. The same inside rule as `session_call_guard`, so a path and its
/// index are never judged by two rules. For the tool that picks the index (the tools lane) and the server's builder gate.
pub fn index_root_admission(probe: &dyn root_api::RootProbe, anchor: &RepoAnchor, index_root: &Path) -> Option<String> {
    if is_inside_anchor(probe, anchor, index_root) {
        return None;
    }
    Some(format!(
        "This Ting session answers only for the repository it was launched in, {}, and its git worktrees, \
         or, launched outside git, only the launch directory and what is below it. The index that covers the path \
         you gave is at {}, outside that repository, so Ting does not answer from it. Use your built-in tools \
         (Read/Grep/Glob) for this code.",
        anchor.root.display(),
        index_root.display()
    ))
}
