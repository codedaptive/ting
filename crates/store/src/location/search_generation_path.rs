use std::path::{Path, PathBuf};

use super::search_index_file_path;

pub fn search_generation_path(store_file: &Path, generation: i64) -> PathBuf {
    let search_file = search_index_file_path(store_file);
    if generation == 0 {
        return search_file;
    }
    let mut name = search_file.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("-{generation}.db"));
    search_file.with_file_name(name)
}
