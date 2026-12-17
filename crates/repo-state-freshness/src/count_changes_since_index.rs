//! Inline read-only status counts on the caller's thread and existing reader.

use std::path::Path;

use super::count_change_core::count_change_core;
use super::PendingChangeCounts;
use ::shared_model::ScanConfig;
use ::graph_api::IndexRead;
use ::store_kit::StoreError;
use ::graph_api::SyncReads;

/// Count added, modified and removed files using discovery settings and full content hashes. A discovered file lost
/// before its read is removed when indexed; one whose read fails otherwise is skipped; indexed files absent from
/// discovery are removed. Reads through the caller's reader directly: no database reopen, worker, deadline, registry or
/// concurrency slot, and reader errors come back unchanged.
/// No index records are written or healed; SQLite may still create WAL/shared-memory files.
pub fn count_changes_since_index<R: IndexRead + SyncReads + ?Sized>(
    sources: &dyn source_api::SourceAccess,
    root: &Path,
    reader: &R,
    scan: &ScanConfig,
) -> Result<PendingChangeCounts, StoreError> {
    count_change_core(sources, root, reader, scan, |_| Ok(()))
}
