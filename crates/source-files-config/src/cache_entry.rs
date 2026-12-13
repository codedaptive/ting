//! One root's validated configuration and the file time that selected it.

use std::time::SystemTime;

use source_files_validation::ParsedConfig;

pub(super) struct CacheEntry {
    pub mtime: SystemTime,
    pub config: ParsedConfig,
}
