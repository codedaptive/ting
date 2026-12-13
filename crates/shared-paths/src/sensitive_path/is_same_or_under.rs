//! String containment with a directory boundary.

use std::path::{MAIN_SEPARATOR, MAIN_SEPARATOR_STR};

/// Fork src/utils.ts:93-96 compares exactly, with the platform separator as the boundary. A root
/// (`/`, `C:\`) already ends with its separator, so none is added: adding one would make a prefix
/// no path under the root starts with (#415). The boundary excludes sibling prefixes.
pub(super) fn is_same_or_under(child: &str, parent: &str) -> bool {
    child == parent
        || child.starts_with(&if parent.ends_with(MAIN_SEPARATOR) {
            parent.to_owned()
        } else {
            format!("{parent}{MAIN_SEPARATOR_STR}")
        })
}
