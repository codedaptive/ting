use std::ffi::OsStr;

use super::foreign_stores::ForeignStores;
use super::without_side_suffix::without_side_suffix;
use super::{ting_entry_of, TingEntry};

impl ForeignStores {
    pub(super) fn own(&self, name: &OsStr) -> bool {
        match ting_entry_of(name) {
            Some(TingEntry::Key) => !self.0.is_empty(),
            Some(TingEntry::Store | TingEntry::StoreSide) => name
                .to_str()
                .is_some_and(|name| self.0.iter().any(|store| store == without_side_suffix(name))),
            _ => false,
        }
    }
}
