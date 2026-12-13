//! Check directory boundaries and turn native filenames into resolver names.

use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

/// The names that are valid UTF-8, in ascending order; a name that is not UTF-8 is dropped.
pub fn sorted_utf8_names(names: impl IntoIterator<Item = OsString>) -> Vec<String> {
    let mut names: Vec<String> = names
        .into_iter()
        .filter_map(|name| name.into_string().ok())
        .collect();
    names.sort();
    names
}

/// Whether `child` is `parent` or lies under it by whole components (`/r2/x` is not under `/r`). With `fold_case`
/// both are lowercased first, as the fork does on win32 because NTFS is case-insensitive; callers pass
/// `cfg!(windows)`.
pub fn is_within_dir(child: &Path, parent: &Path, fold_case: bool) -> bool {
    if fold_case {
        let lower = |p: &Path| PathBuf::from(p.to_string_lossy().to_lowercase());
        return is_within_dir(&lower(child), &lower(parent), false);
    }
    child
        .strip_prefix(parent)
        .is_ok_and(|rest| rest.components().all(|c| matches!(c, Component::Normal(_))))
}
