//! Real spellings of the system roots.

use std::collections::HashSet;
use std::path::Path;
use std::sync::OnceLock;

use super::fold_path_case::fold_path_case;
use super::native_real_path::native_real_path;
use super::sensitive_paths::SENSITIVE_PATHS;

/// Fork src/utils.ts:290-303 reads native system roots once: these directories do not move.
pub(super) fn sensitive_system_paths() -> &'static HashSet<String> {
    static REAL_PATHS: OnceLock<HashSet<String>> = OnceLock::new();
    REAL_PATHS.get_or_init(|| {
        SENSITIVE_PATHS
            .iter()
            .filter(|entry| is_native(entry))
            .filter_map(|entry| native_real_path(Path::new(entry)))
            .map(|real| fold_path_case(&real.to_string_lossy()))
            .collect()
    })
}

/// Fork src/utils.ts:294-299 keeps only this platform's entries: drive paths (`c:\...`) on
/// Windows, where `/` would resolve to the current drive's root and refuse every project at a
/// drive root; entries starting with `/` elsewhere.
fn is_native(entry: &str) -> bool {
    if cfg!(windows) {
        matches!(entry.as_bytes(), [drive, b':', b'\\', ..] if drive.is_ascii_lowercase())
    } else {
        entry.starts_with('/')
    }
}
