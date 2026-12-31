use std::fs;
use std::io;
use std::path::Path;

use ::shared::FileSource;

use super::lock_config_cache::lock_config_cache;
use super::merge_include_ignored_bytes::merge_include_ignored_bytes;
use super::PROJECT_CONFIG_FILENAME;

pub fn add_include_ignored_patterns_with(
    files: &dyn FileSource,
    root: &Path,
    patterns: &[String],
) -> io::Result<usize> {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let (bytes, added) = merge_include_ignored_bytes(
        files.read_file(&file, u64::MAX).map(|read| read.bytes),
        &file,
        patterns,
    )?;
    fs::write(&file, bytes)?;
    cache.clear();
    Ok(added)
}
