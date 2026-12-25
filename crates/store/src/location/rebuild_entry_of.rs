use std::ffi::OsStr;

use super::ting_db_name::ting_db_name;
use super::without_side_suffix::without_side_suffix;

pub(super) fn rebuild_entry_of(name: &OsStr) -> bool {
    name.to_str().is_some_and(|name| ting_db_name(without_side_suffix(name)))
}
