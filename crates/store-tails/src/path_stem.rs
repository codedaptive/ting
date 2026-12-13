//! `path_stem`: a path's last segment up to its first dot. Shared by `module_tail` and `reference_name_tail`.

use super::file_name_stem::file_name_stem;

/// The last segment of `path` (trailing slashes ignored) up to its first dot: `./pages/Team` gives `Team`,
/// `a/b.dart` gives `b`. A segment of dots only (`..`, `.`) or an empty one gives the empty string: such a path
/// names a folder only through the referring file's location.
pub(super) fn path_stem(path: &str) -> &str {
    let trimmed = path.trim_end_matches('/');
    let stem = file_name_stem(&trimmed[trimmed.rfind('/').map_or(0, |slash| slash + 1)..]);
    if stem.chars().all(|c| c == '.') {
        ""
    } else {
        stem
    }
}
