use std::path::{Path, PathBuf};

pub fn search_index_file_path(store_file: &Path) -> PathBuf {
    store_file.with_extension("search.db")
}
