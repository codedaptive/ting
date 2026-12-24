use std::io;
use std::path::{Path, PathBuf};

use super::search_tier_suffix;

pub fn search_index_files(search_file: &Path) -> io::Result<Vec<PathBuf>> {
    let folder = search_file
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let entries = match folder.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = search_file.with_file_name(entry.file_name());
        if search_tier_suffix(search_file, &path).is_some() && entry.file_type()?.is_file() {
            files.push(path);
        }
    }
    files.sort_by_cached_key(|path| (path.as_path() != search_file, path.clone()));
    Ok(files)
}
