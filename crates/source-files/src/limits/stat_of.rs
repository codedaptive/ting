use std::fs::Metadata;

use super::{modified_millis, SourceStat};

pub fn stat_of(metadata: &Metadata, size: u64) -> SourceStat {
    SourceStat { size, modified_at: modified_millis(metadata).unwrap_or(0) }
}
