//! `same_directory`: whether two paths name one folder, however each is spelled.

use std::path::Path;

use super::path_identity::path_identity;

/// The fork's `sameDirectory`. git answers with the on-disk spelling (links followed) while callers hand in theirs,
/// so the two are compared by their canonical form, lowercased on Windows where NTFS ignores case. For comparing
/// only: the paths this module returns keep their own spelling.
pub(super) fn same_directory(a: &Path, b: &Path) -> bool {
    a == b || path_identity(a) == path_identity(b)
}

