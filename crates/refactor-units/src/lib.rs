//! Project Python files and their imports into the units used by refactor-candidates.
mod imports;

use index_data::units::Units;
use std::collections::HashSet;
pub use imports::bind;

/// Give the root unit an explicit name in answers.
pub fn folder(path: &str) -> String {
    if path.is_empty() { ".".into() } else { path.into() }
}

/// Record both short and dotted names of the containing Python folder.
pub fn python_unit(path: &str, out: &mut Units) -> String {
    let dir = resolve_base_paths::dir_of(path);
    let unit = folder(dir);
    out.names.entry(unit.clone()).or_default()
        .extend([dir.rsplit('/').next().unwrap_or(dir).into(), dir.replace('/', ".")]);
    unit
}

/// Explicit exports override the default underscore convention for top-level names and owners.
pub fn visible(
    name: &str,
    qualified: &str,
    method: bool,
    public: bool,
    exports: Option<&HashSet<String>>,
) -> bool {
    let exported = |item: &str| exports.map_or(!item.starts_with('_'), |s| s.contains(item));
    if method {
        !name.starts_with('_') && qualified.rsplit_once("::").is_some_and(|(owner, _)| exported(owner))
    } else {
        public && exported(name)
    }
}
