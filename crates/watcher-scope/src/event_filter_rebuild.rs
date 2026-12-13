//! `EventFilter::rebuild`: reload the settings and remake the scope after a scope file changed.

use std::sync::Arc;

use super::event_filter::EventFilter;
use ::source_files::build_scope_ignore;

impl EventFilter {
    /// One `git ls-files` pass (embedded-repo discovery), paid per scope-file edit, never per event.
    pub fn rebuild(&mut self) {
        self.config = (self.source)();
        self.scope = Arc::new(build_scope_ignore(&self.root, &self.config, None));
    }
}
