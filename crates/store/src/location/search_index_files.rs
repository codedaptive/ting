use std::io;
use std::path::{Path, PathBuf};

use super::search_tier_suffix;
use super::sibling_files::sibling_files;

pub fn search_index_files(search_file: &Path) -> io::Result<Vec<PathBuf>> {
    let mut files = sibling_files(search_file, |p| search_tier_suffix(search_file, p).is_some())?;
    files.sort_by_cached_key(|path| (path.as_path() != search_file, path.clone()));
    Ok(files)
}
