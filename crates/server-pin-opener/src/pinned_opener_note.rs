//! `PinnedOpener::note`, one root's log line (fork 4fdda779 pinned-open.ts:148-157).

use super::PinnedOpener;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

impl PinnedOpener {
    /// Logs `[Ting MCP] Pinned project <root> <what>` unless that exact `what` is the root's entry in
    /// `last_logged`, and records `what` as its entry.
    pub(super) fn note(&self, last_logged: &mut HashMap<PathBuf, String>, root: &Path, what: String) {
        if last_logged.get(root) == Some(&what) {
            return;
        }
        self.deps.log(&format!("[Ting MCP] Pinned project {} {what}", root.display()));
        last_logged.insert(root.to_path_buf(), what);
    }
}
