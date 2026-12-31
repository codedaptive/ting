use std::path::{Path, PathBuf};

pub fn search_delta_path(search_file: &Path) -> PathBuf {
    let mut name = search_file.file_stem().unwrap_or_default().to_os_string();
    name.push("-delta.db");
    search_file.with_file_name(name)
}
