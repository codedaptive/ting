//! `is_within_dir`: the fork's `isWithinDir` and `isSameOrUnder` (src/utils.ts:86-108), by whole components.

use std::path::{Component, Path, PathBuf};

/// Whether `child` is `parent` or lies under it by whole components (`/r2/x` is not under `/r`). With `fold_case`
/// both are lowercased first, as the fork does on win32 because NTFS is case-insensitive; callers pass
/// `cfg!(windows)`.
pub(super) fn is_within_dir(child: &Path, parent: &Path, fold_case: bool) -> bool {
    if fold_case {
        let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
        return is_within_dir(&lower(child), &lower(parent), false);
    }
    child
        .strip_prefix(parent)
        .is_ok_and(|rest| rest.components().all(|c| matches!(c, Component::Normal(_))))
}
