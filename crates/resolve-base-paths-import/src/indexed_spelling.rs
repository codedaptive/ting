//! `indexed_spelling`: a path as the index keys its files.

use super::is_esm_language::is_esm_language;
use resolve_base_paths::normalize_path;
use ::shared_model::Language;

/// An ES module specifier is read lexically (Node, tsc and the bundlers alike): `.` and empty segments drop out and
/// `..` folds, so `src/widgets/Chart//index.tsx` is `src/widgets/Chart/index.tsx`. A trailing slash still names a
/// folder. Other languages keep the path as found.
pub fn indexed_spelling(path: &str, language: Language) -> String {
    let odd = path.contains("//")
        || path
            .split('/')
            .any(|segment| segment == "." || segment == "..");
    if is_esm_language(language) && odd {
        // `path.posix.normalize` keeps a trailing slash: `Chart/` still names a folder.
        let folded = normalize_path(path);
        if path.ends_with('/') && !folded.is_empty() {
            format!("{folded}/")
        } else {
            folded
        }
    } else {
        path.to_string()
    }
}
