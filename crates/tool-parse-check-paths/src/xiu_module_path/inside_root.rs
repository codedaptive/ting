//! `inside_root`: a C1 or C2 `file` argument as the index's key, when it stays inside the project root.

use ::graph::disk::path_within_root;
use ::resolve_base::paths::lexical_normalize;
use ::tool_support::handlers::xiu::root_relative;
use std::path::Path;

/// `file` resolved against `root` with `.` and `..` applied on the text, as the index's `/`-separated key; None when
/// it leaves the root, lexically or, for a path on disk, through a symlink.
pub(crate) fn inside_root(root: &Path, file: &str) -> Option<String> {
    let lexical = lexical_normalize(&root.join(file));
    let rel = root_relative(&lexical_normalize(root), &lexical)?;
    (!lexical.exists() || path_within_root(root, file).is_some()).then_some(rel)
}
