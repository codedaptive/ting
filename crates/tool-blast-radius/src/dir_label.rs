//! `dir_label`: the directory label of a file.

/// The fork's `dirLabel` (blast.ts:616-619): the file's directory with a trailing `/`, or `(root)` for a
/// top-level file.
pub fn dir_label(path: &str) -> String {
    path.rfind('/')
        .map_or_else(|| "(root)".to_string(), |cut| format!("{}/", &path[..cut]))
}
