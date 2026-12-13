//! Case folding for sensitive-folder comparisons.

/// Fork src/utils.ts:252-254 folds on the platforms whose default filesystems ignore case.
pub(super) fn fold_path_case(path: &str) -> String {
    if cfg!(any(target_os = "macos", target_os = "windows")) {
        path.to_lowercase()
    } else {
        path.to_owned()
    }
}
