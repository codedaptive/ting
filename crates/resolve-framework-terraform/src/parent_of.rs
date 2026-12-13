//! `parent_of`: one directory up (fork 4fdda779 src/resolution/frameworks/terraform.ts:243-248).

use ::resolve_base::paths::dir_of;

/// The parent of a stored directory: `""` (the project root) for a top-level directory, `None` for the root itself.
pub(crate) fn parent_of(dir: &str) -> Option<&str> {
    (!dir.is_empty()).then(|| dir_of(dir))
}
