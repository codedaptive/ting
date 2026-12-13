//! One root's validated configuration and the file time that selected it.

use std::time::SystemTime;

use source_data::ParsedConfig;

pub(super) struct CacheEntry {
    pub mtime: SystemTime,
    pub config: ParsedConfig<shared_model::Language>,
}
