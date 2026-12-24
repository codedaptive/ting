use std::ffi::OsStr;
use std::path::Path;

use super::is_foreign_db_file::is_foreign_db_file;
use super::whole_listing::whole_listing;
use super::without_side_suffix::without_side_suffix;
use super::{ting_entry_of, RemovalFailure, TingEntry};

pub(super) struct ForeignStores(Vec<String>);

impl ForeignStores {
    pub(super) fn in_folder(folder: &Path) -> Result<Self, RemovalFailure> {
        let mut names = Vec::new();
        for (entry, file_type) in whole_listing(folder)? {
            let name = entry.file_name();
            if !file_type.is_file() || ting_entry_of(&name) != Some(TingEntry::Store) {
                continue;
            }
            if is_foreign_db_file(&entry.path()) {
                names.extend(name.to_str().map(str::to_owned));
            }
        }
        Ok(Self(names))
    }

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
