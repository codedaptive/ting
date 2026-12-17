//! `flush_bundles`: write a build's waiting bundles and count what the store wrote.

use std::time::Instant;

use index_time::elapsed_ms;
use crate::file_bundle::FileBundle;
use index_data::IndexResult;
use index_data::{IndexPhase, IndexProgress};
use graph_data::BatchReport;
use graph_data::GraphError;

/// Writes what `buffer` holds with `write`, one call, so one transaction (nothing when it is empty), adds the
/// store's row counts and the write time to `result`, adds the files to `written`, empties `buffer`, and reports
/// `Storing` with the files written so far. A cold build writes with `write_bundles`; a sync with a write that
/// also deletes the files' old rows in the same transaction.
pub fn flush_bundles(
    buffer: &mut Vec<FileBundle>,
    write: &mut dyn FnMut(&[FileBundle]) -> Result<BatchReport, GraphError>,
    result: &mut IndexResult<impl Sized>,
    written: &mut usize,
    progress: &mut dyn FnMut(&IndexProgress),
) -> Result<(), GraphError> {
    if buffer.is_empty() {
        return Ok(());
    }
    let began = Instant::now();
    let report = write(buffer)?;
    result.timings.write_ms += elapsed_ms(began.elapsed());
    result.nodes_created += report.nodes;
    result.edges_created += report.edges;
    result.references_stored += report.references;
    *written += buffer.len();
    buffer.clear();
    let total = result.files_discovered;
    progress(&IndexProgress {
        phase: IndexPhase::Storing,
        current: *written,
        total,
        current_file: None,
    });
    Ok(())
}
