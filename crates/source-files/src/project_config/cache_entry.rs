use super::parsed_config::ParsedConfig;

pub(super) struct CacheEntry {
    pub mtime: i64,
    pub size: u64,
    pub config: ParsedConfig,
}
