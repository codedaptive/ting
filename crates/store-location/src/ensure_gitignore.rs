//! `ensure_gitignore`: create or upgrade the generated ignore file that keeps the data folder out of git.

use std::path::Path;

use super::gitignore_content::GITIGNORE_CONTENT;

const GITIGNORE_MARKER: &str = "# Ting data files";

use shared_text::is_js_whitespace as js_whitespace;

/// Best-effort: write an absent/unreadable file or a generated default without a bare wildcard.
/// Leave other readable contents unchanged; false means a needed write failed.
pub(super) fn ensure_gitignore(path: &Path) -> bool {
    if let Ok(bytes) = std::fs::read(path) {
        // Node's UTF-8 read is lossy; invalid bytes do not make a user file absent or unreadable.
        let existing = String::from_utf8_lossy(&bytes);
        let header = existing.trim_start_matches(js_whitespace);
        let generated = header.starts_with(GITIGNORE_MARKER);
        let wildcard = existing.split('\n').any(|line| line.trim_matches(js_whitespace) == "*");
        if !generated || wildcard {
            return true;
        }
    }
    std::fs::write(path, GITIGNORE_CONTENT).is_ok()
}
