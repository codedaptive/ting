use crate::lock_config_cache::lock_config_cache;
use source_data::PROJECT_CONFIG_FILENAME;
use source_model::merge_patterns;
use std::{fs, io, path::Path};

/// Add patterns exactly as given, preserving existing strings (including blanks and duplicates), dropping nonstrings.
/// Write JavaScript-compatible two-space pretty JSON with a newline even if nothing is added. Invalid strict JSON
/// is left intact with `InvalidData`; read failures create a fresh object and write failures propagate.
/// A successful write invalidates every root's cache. Returns the number actually added.
pub fn add_include_ignored_patterns(root: &Path, patterns: &[String]) -> io::Result<usize> {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let (text, added) = merge_patterns(fs::read(&file).ok().as_deref(), patterns)?;
    fs::write(&file, text)?;
    cache.clear();
    Ok(added)
}
