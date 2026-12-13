//! `IndexSeams::default`: a cold build's own extraction, budget and clock.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::index_seams::IndexSeams;
use index_extract::extract_one_with;
use crate::parse_budget::parse_budget;
use index_workers::SystemClock;

impl Default for IndexSeams {
    /// `extract_one_with`, `parse_budget` of the file's size on disk (of 0 bytes, 10 s, when the stat fails), and
    /// `SystemClock`.
    fn default() -> Self {
        Self { extract: Arc::new(extract_one_with), budget: Arc::new(size_budget), clock: Arc::new(SystemClock::new()) }
    }
}

/// `parse_budget` of the size on disk of `root`/`path`, or of 0 bytes when it cannot be read.
fn size_budget(root: &Path, path: &str) -> Option<Duration> {
    Some(parse_budget(std::fs::metadata(root.join(path)).map_or(0, |meta| meta.len())))
}
