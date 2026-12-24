use std::path::Path;

use super::is_foreign_store_file::is_foreign_store_file;
use super::whole_listing::whole_listing;
use super::{ting_entry_of, RemovalFailure, TingEntry};

pub(super) struct ForeignStores(pub(super) Vec<String>);

impl ForeignStores {
    pub(super) fn in_folder(folder: &Path, may_probe: bool) -> Result<Self, RemovalFailure> {
        let mut names = Vec::new();
        for (entry, file_type) in whole_listing(folder)? {
            let name = entry.file_name();
            if !file_type.is_file() || ting_entry_of(&name) != Some(TingEntry::Store) {
                continue;
            }
            if is_foreign_store_file(&entry.path(), may_probe) {
                names.extend(name.to_str().map(str::to_owned));
            }
        }
        Ok(Self(names))
    }
}
