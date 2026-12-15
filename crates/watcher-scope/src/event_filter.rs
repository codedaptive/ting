//! `EventFilter`: the watcher's scope, built from `::extract_base`'s discovery rules.

use std::path::PathBuf;
use std::sync::Arc;

use ::shared_model::ScanConfig;
use ::source_model::ScopeIgnore;

/// The project's scan settings and the scope matcher `build_scope_ignore` makes from them (built-in defaults, root
/// `.gitignore`, `.git/info/exclude`, `core.excludesFile`, the folders git reports ignored, embedded repos under
/// their own rules, `ccting.json` include and exclude): the same construction discovery uses, so the watcher's
/// scope cannot drift from the index's. Rebuilt whenever a file it is derived from changes.
pub struct EventFilter {
    pub(super) root: PathBuf,
    /// Loads the project's settings; called at build and at each rebuild, so an edited `ccting.json` counts.
    pub(super) source: Arc<dyn Fn() -> ScanConfig + Send + Sync>,
    /// The settings `source` gave last; its `index_folder` names the index whose data folders are always ignored.
    pub(super) config: ScanConfig,
    pub scope: Arc<ScopeIgnore>,
}
