//! `EventFilter::build`: make the scope from the project's current settings.

use std::path::Path;
use std::sync::Arc;

use super::event_filter::EventFilter;
use ::source_files::build_scope_ignore;
use ::source_model::ScanConfig;

impl EventFilter {
    /// Loads the settings from `source` and builds the scope for `root`.
    pub fn build(root: &Path, source: Arc<dyn Fn() -> ScanConfig + Send + Sync>) -> EventFilter {
        let config = source();
        let scope = Arc::new(build_scope_ignore(root, &config, None));
        EventFilter { root: root.to_path_buf(), source, config, scope }
    }
}
