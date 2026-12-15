//! `new_index_result`: a build's result before its first file.

use crate::{IndexResult, ResolutionOutcome};
use crate::IndexTimings;

impl<R> IndexResult<R> {
    /// The result a build or a sync's re-extraction starts from: `files_discovered` files to extract, discovery's time
    /// as `scan_ms`, every outcome and row count zero, no discovery skip summary, resolution not run yet.
    pub fn new(files_discovered: usize, scan_ms: f64) -> Self {
        IndexResult {
            success: false,
            cancelled: false,
            files_discovered,
            files_skipped_unsupported: None,
            top_unsupported_extensions: None,
            files_indexed: 0,
            files_unsupported: 0,
            files_skipped: 0,
            files_errored: 0,
            nodes_created: 0,
            edges_created: 0,
            references_stored: 0,
            errors: Vec::new(),
            resolution: ResolutionOutcome::NotRun { reason: String::new() },
            timings: IndexTimings { scan_ms, ..IndexTimings::default() },
            warnings: Vec::new(),
        }
    }
}
