use std::path::Path;

use ::shared::{EntryKind, FileSource};

use super::cache_entry::CacheEntry;
use super::lock_config_cache::lock_config_cache;
use super::parse_config::parse_config;
use super::parsed_config::ParsedConfig;
use super::PROJECT_CONFIG_FILENAME;
use crate::DiskFileSource;

pub(super) fn load_parsed_config(root: &Path) -> ParsedConfig {
    let mut cache = lock_config_cache();
    let file = root.join(PROJECT_CONFIG_FILENAME);
    let Some(stat) = DiskFileSource.metadata(&file).ok().filter(|m| m.kind != EntryKind::Other) else {
        cache.remove(root);
        return ParsedConfig::default();
    };
    let Some(mtime) = stat.modified_at else {
        cache.remove(root);
        drop(cache);
        return parse_config(&DiskFileSource, &file);
    };
    if let Some(entry) = cache.get(root).filter(|entry| entry.mtime == mtime && entry.size == stat.size) {
        return entry.config.clone();
    }
    let config = parse_config(&DiskFileSource, &file);
    cache.insert(root.to_path_buf(), CacheEntry { mtime, size: stat.size, config: config.clone() });
    config
}
