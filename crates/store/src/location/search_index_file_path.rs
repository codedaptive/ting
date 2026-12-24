use std::path::{Path, PathBuf};

use super::DATABASE_FILENAME;

pub fn search_index_file_path(store_file: &Path) -> PathBuf {
    if store_file.file_name().is_some_and(|name| name == DATABASE_FILENAME) {
        return store_file.with_file_name("ccting-search.db");
    }
    store_file.with_extension("search.db")
}
