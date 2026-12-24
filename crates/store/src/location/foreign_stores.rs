use std::path::Path;

use super::is_foreign_store_file::is_foreign_store_file;
use super::whole_listing::whole_listing;
use super::{ting_entry_of, RemovalFailure, TingEntry};

pub(super) struct ForeignStores(pub(super) Vec<String>);

impl ForeignStores {
    pub(super) fn in_folder(folder: &Path, in_rebuild: bool) -> Result<Self, RemovalFailure> {
        let mut names = Vec::new();
        for (entry, file_type) in whole_listing(folder)? {
            let name = entry.file_name();
            if !file_type.is_file() || ting_entry_of(&name) != Some(TingEntry::Store) {
                continue;
            }
            let foreign = if in_rebuild {
                !entry.metadata().is_ok_and(|metadata| metadata.len() == 0)
            } else {
                is_foreign_store_file(&entry.path())
            };
            if foreign {
                names.extend(name.to_str().map(str::to_owned));
            }
        }
        Ok(Self(names))
    }
}
