//! `IndexResult`: what a cold build did.

use crate::index_timings::IndexTimings;
use crate::resolution_outcome::ResolutionOutcome;
use crate::unsupported_extension_count::UnsupportedExtensionCount;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use shared_model::ExtractionError;

/// A completed or interrupted build. Store callers supply resolver statistics as `R`.
/// Wire readers use `()` because only resolution failures travel in replies.
/// The extraction counts add up to `files_discovered` when the build ran to the
/// end: `files_indexed + files_unsupported + files_skipped + files_errored`. The row counts are what the store's
/// writer reports it wrote.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", bound = "")]
pub struct IndexResult<R = ()> {
    /// The build ran to the end and every write succeeded. A file's own error or a callback synthesis failure
    /// does not make it false.
    pub success: bool,
    /// The build was cancelled; what was written before stays written.
    pub cancelled: bool,
    /// Files discovery accepted.
    pub files_discovered: usize,
    /// Visible, nonexcluded files with a nonempty suffix that discovery rejected as unsupported, separate from
    /// the extraction counts. Absent for a zero tally, sync re-extraction, or cancellation already requested at
    /// the post-discovery metadata snapshot.
    #[serde(skip)]
    pub files_skipped_unsupported: Option<usize>,
    /// At most five unsupported extensions, by descending count then shared locale order; present with the
    /// nonzero discovery total and absent whenever `files_skipped_unsupported` is absent.
    #[serde(skip)]
    pub top_unsupported_extensions: Option<Vec<UnsupportedExtensionCount>>,
    /// Files extracted and stored; an oversize file (stored under its stamp) counts here only in a file-level language.
    pub files_indexed: usize,
    /// Files stored without nodes because no extractor serves their language yet.
    pub files_unsupported: usize,
    /// Files not text to index (not stored), and empty extraction results outside file-level languages (stored).
    pub files_skipped: usize,
    /// Files whose extraction or read failed: deferred, failed and errored results are stored with their errors;
    /// unreadable ones are not stored.
    pub files_errored: usize,
    /// Nodes written.
    pub nodes_created: usize,
    /// Edges written: extraction's, resolution's and, in a cold build, callback synthesis's.
    pub edges_created: usize,
    /// Unresolved references written.
    pub references_stored: usize,
    /// Every file's errors and warnings, in sorted path order.
    pub errors: Vec<ExtractionError>,
    /// Whether resolution ran, and what it did.
    #[serde(
        rename = "resolutionError",
        serialize_with = "write_error",
        deserialize_with = "read_error",
        default = "unreported"
    )]
    pub resolution: ResolutionOutcome<R>,
    /// Where the time went.
    #[serde(rename = "totalMs", serialize_with = "write_total", deserialize_with = "read_total")]
    pub timings: IndexTimings,
    /// What went wrong without failing the build: a search sidecar call, callback synthesis or its edge count that failed.
    pub warnings: Vec<String>,
}

/// The builder reports a resolution failure but sends no resolver statistics.
fn write_error<R, S: Serializer>(outcome: &ResolutionOutcome<R>, s: S) -> Result<S::Ok, S::Error> {
    match outcome {
        ResolutionOutcome::Failed { error } => s.serialize_some(error),
        _ => s.serialize_none(),
    }
}

fn unreported<R>() -> ResolutionOutcome<R> {
    ResolutionOutcome::NotRun {
        reason: "the builder's answer does not report resolution".into(),
    }
}

fn read_error<'de, R, D: Deserializer<'de>>(d: D) -> Result<ResolutionOutcome<R>, D::Error> {
    Ok(match Option::<String>::deserialize(d)? {
        Some(error) => ResolutionOutcome::Failed { error },
        None => unreported(),
    })
}

/// Only the elapsed total crosses the builder connection.
fn write_total<S: Serializer>(timings: &IndexTimings, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_f64(timings.total_ms)
}

fn read_total<'de, D: Deserializer<'de>>(d: D) -> Result<IndexTimings, D::Error> {
    Ok(IndexTimings {
        total_ms: f64::deserialize(d)?,
        ..IndexTimings::default()
    })
}
