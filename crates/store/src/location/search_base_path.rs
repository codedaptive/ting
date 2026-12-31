use std::path::{Path, PathBuf};

pub fn search_base_path(search_file: &Path, generation: i64) -> PathBuf {
    let mut name = search_file.file_stem().unwrap_or_default().to_os_string();
    name.push(format!("-base-{generation}.db"));
    search_file.with_file_name(name)
}
