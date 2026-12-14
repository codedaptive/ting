//! `inside_root`: a C1 or C2 `file` argument as the index's key, when it stays inside the project root.

use ::resolve_base_paths::lexical_normalize;
use tool_support_xiu::root_relative;
use tool_protocol::ProjectHandle;
use std::io::ErrorKind;

/// `file` resolved against `root` with `.` and `..` applied on the text, as the index's `/`-separated key; None when
/// it leaves the root, lexically or, for a path on disk, through a symlink.
pub(crate) fn inside_root(project: &dyn ProjectHandle, file: &str) -> Option<String> {
    let root = project.root();
    let lexical = lexical_normalize(&root.join(file));
    let rel = root_relative(&lexical_normalize(root), &lexical)?;
    let sources = project.sources();
    // A missing target (including a dangling link) still has a lexical index key.
    (sources.path_within_root(root, file).is_some()
        || sources.stat(&lexical).is_err_and(|e| matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)))
        .then_some(rel)
}
