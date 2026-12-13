//! `FileWatcher::scope`: the scope matcher the watcher filters by now.

use std::sync::Arc;

use super::FileWatcher;
use ::source_files::ScopeIgnore;

impl FileWatcher {
    /// The matcher `build_scope_ignore` made from the project's settings at start, or at the last scope-file edit:
    /// the one a scoped sync can judge paths by (`sync_paths`' `scope`) instead of building its own. `None` only
    /// before the watcher's state was made, which a started watcher is past.
    pub fn scope(&self) -> Option<Arc<ScopeIgnore>> {
        self.shared.scope.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}
