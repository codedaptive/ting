//! Validate the configured data directory name without reading the environment.

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use graph_data::DEFAULT_INDEX_DIR;

/// The data directory name for `configured`, trimmed before validation (`None`, empty or blank uses `.ccting`).
/// A trimmed value of `.`, anything containing `..`, `/` or `\`, or an absolute path is ignored in favor of
/// `.ccting`, with one warning per process on stderr shared by all callers. These checks reject explicit
/// traversal and project-root paths; they do not resolve symlinks. stdout is left alone: it is the MCP protocol channel.
pub(super) fn configured_index_dir_name(configured: Option<&str>) -> String {
    static WARNED: AtomicBool = AtomicBool::new(false);
    let Some(raw) = configured.map(str::trim).filter(|raw| !raw.is_empty()) else {
        return DEFAULT_INDEX_DIR.to_string();
    };
    let invalid =
        raw == "." || raw.contains("..") || raw.contains('/') || raw.contains('\\') || Path::new(raw).is_absolute();
    if !invalid {
        return raw.to_string();
    }
    if !WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "[ccting] Ignoring invalid CCTING_DIR=\"{raw}\" — it must be a plain directory name (no path \
             separators, no \"..\", not absolute). Using \"{DEFAULT_INDEX_DIR}\"."
        );
    }
    DEFAULT_INDEX_DIR.to_string()
}
