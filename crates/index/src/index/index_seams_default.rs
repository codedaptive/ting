use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use super::index_seams::IndexSeams;
use super::{extract_one_with, parse_budget, SystemClock};
use ::source_files::DiskFileSource;

impl Default for IndexSeams {
    fn default() -> Self {
        Self {
            extract: Arc::new(|root, path, overrides, indexed_at, frameworks, cancel| {
                extract_one_with(&DiskFileSource, root, path, overrides, indexed_at, frameworks, cancel)
            }),
            budget: Arc::new(size_budget),
            memory: Arc::new(crate::resolve_pool::memory_budget_bytes),
            clock: Arc::new(SystemClock::new()),
        }
    }
}

fn size_budget(root: &Path, path: &str) -> Option<Duration> {
    Some(parse_budget(std::fs::metadata(root.join(path)).map_or(0, |meta| meta.len())))
}
