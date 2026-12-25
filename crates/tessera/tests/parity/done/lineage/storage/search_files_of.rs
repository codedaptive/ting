use std::path::{Path, PathBuf};

pub fn search_files_of(search_file: &Path) -> Result<Vec<PathBuf>, String> {
    store::location::search_index_files(search_file).map_err(|e| format!("{}: {e}", search_file.display()))
}
