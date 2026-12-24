use std::path::Path;

use super::whole_listing::whole_listing;
use super::{judge_store_file, ting_entry_of, RemovalFailure, StoreFileVerdict, TingEntry};

pub(super) struct ForeignStores(pub(super) Vec<String>);

impl ForeignStores {
    pub(super) fn in_folder(folder: &Path) -> Result<Self, RemovalFailure> {
        let mut names = Vec::new();
        for (entry, _) in whole_listing(folder)? {
            let name = entry.file_name();
            if ting_entry_of(&name) == Some(TingEntry::Store)
                && matches!(judge_store_file(&entry.path()), StoreFileVerdict::Foreign | StoreFileVerdict::Unknown)
            {
                names.extend(name.to_str().map(str::to_owned));
            }
        }
        Ok(Self(names))
    }
}
