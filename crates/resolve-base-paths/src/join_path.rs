//! `join_path`: a directory and a relative path, normalized.

use super::normalize_path::normalize_path;

/// `dir` joined with `rel` and normalized (`path.join` over project-relative paths). `rel` must be relative: a caller
/// that can be handed an absolute path turns it root-relative first (an `extends` value) or skips it (a `file:` value).
pub fn join_path(dir: &str, rel: &str) -> String {
    normalize_path(&format!("{dir}/{rel}"))
}
