use std::collections::HashMap;

use super::disk_content_hash::DiskContent;
use super::stat_says_unchanged;
use ::source_files::SourceStat;

#[derive(Default)]
pub(super) struct ContentMemo(pub HashMap<String, DiskContent>);

impl ContentMemo {
    pub fn lookup(&self, path: &str, current: SourceStat) -> Option<&DiskContent> {
        self.0.get(path).filter(|entry| {
            stat_says_unchanged(Some(entry.stat), entry.hashed_at, current)
        })
    }
}
