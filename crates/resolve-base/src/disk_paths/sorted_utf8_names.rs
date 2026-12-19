//! `sorted_utf8_names`: directory entry names as sorted `String`s, with the names that are not UTF-8 left out.

use std::ffi::OsString;

/// The names that are valid UTF-8, in ascending order; a name that is not UTF-8 is dropped.
pub(super) fn sorted_utf8_names(names: impl IntoIterator<Item = OsString>) -> Vec<String> {
    let mut names: Vec<String> = names
        .into_iter()
        .filter_map(|name| name.into_string().ok())
        .collect();
    names.sort();
    names
}
