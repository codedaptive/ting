//! One mtime-guarded snapshot per project root, shared by all field loaders.

use std::fs;
use std::path::Path;

use crate::cache_entry::CacheEntry;
use crate::lock_config_cache::lock_config_cache;
use source_files_validation::parse_config;
use source_files_validation::ParsedConfig;
use source_files_validation::PROJECT_CONFIG_FILENAME;

pub(super) fn load_parsed_config(root: &Path) -> ParsedConfig {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let Ok(mtime) = fs::metadata(&file).and_then(|metadata| metadata.modified()) else {
        cache.remove(root);
        return ParsedConfig::default();
    };
    if let Some(entry) = cache.get(root) {
        if entry.mtime == mtime {
            return entry.config.clone();
        }
    }
    let config = parse_config(&file);
    cache.insert(root.to_path_buf(), CacheEntry { mtime, config: config.clone() });
    config
}
