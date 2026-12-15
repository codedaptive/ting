//! `normalize_index_path`: a changed-file argument in the project-relative, forward-slash form the index stores
//! (`codegraph.ts:2106-2114` at `4fdda779`).

use std::path::Path;

/// `file_path` trimmed, made relative to `project_root` when absolute, with `.` and `..` segments collapsed as
/// Node's POSIX `path.normalize` does, back-slashes turned into `/` and a leading `./` dropped; empty when blank.
pub(super) fn normalize_index_path(file_path: &str, project_root: &Path) -> String {
    let trimmed = file_path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let relative = if trimmed.starts_with('/') {
        posix_relative(&project_root.to_string_lossy(), trimmed)
    } else {
        trimmed.to_string()
    };
    let normalized = ::shared_text::posix_normalize(&relative).replace('\\', "/");
    match normalized.strip_prefix("./") {
        Some(rest) => rest.to_string(),
        None => normalized,
    }
}

/// Node's `path.posix.relative` for two absolute paths: `..` for each of `from`'s segments past the shared
/// prefix, then the rest of `to`; empty when they name the same place.
fn posix_relative(from: &str, to: &str) -> String {
    let from = ::shared_text::posix_normalize(from);
    let to = ::shared_text::posix_normalize(to);
    let from: Vec<&str> = from.split('/').filter(|s| !s.is_empty()).collect();
    let to: Vec<&str> = to.split('/').filter(|s| !s.is_empty()).collect();
    let shared = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut parts = vec![".."; from.len() - shared];
    parts.extend(&to[shared..]);
    parts.join("/")
}
