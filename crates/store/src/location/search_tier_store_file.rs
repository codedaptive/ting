use std::path::{Path, PathBuf};

use super::{search_index_file_path, search_tier_suffix, DATABASE_FILENAME};

pub(crate) fn search_tier_store_file(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    std::iter::once(DATABASE_FILENAME.to_owned())
        .chain(name.match_indices('.').map(|(at, _)| format!("{}.db", &name[..at])))
        .map(|store| path.with_file_name(store))
        .find(|store| search_tier_suffix(&search_index_file_path(store), path).is_some())
}
