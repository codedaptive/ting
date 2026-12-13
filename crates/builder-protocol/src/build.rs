use index::{IndexResult, ResolutionOutcome};
use serde::{Deserialize, Serialize};
use shared::ExtractionError;

/// What a build did, on the wire: `IndexResult`'s counts, errors and warnings field for field (but for
/// `files_skipped_unsupported`, which it does not carry), its resolution reduced to the error that stopped it
/// (`resolution_error`, set only for `ResolutionOutcome::Failed`) and its timings to `total_ms`. Built only by `From<&IndexResult>`, so the index types need no serde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildAnswer {
    pub success: bool,
    pub cancelled: bool,
    pub files_discovered: usize,
    pub files_indexed: usize,
    pub files_unsupported: usize,
    pub files_skipped: usize,
    pub files_errored: usize,
    pub nodes_created: usize,
    pub edges_created: usize,
    pub references_stored: usize,
    pub errors: Vec<ExtractionError>,
    pub resolution_error: Option<String>,
    pub total_ms: f64,
    pub warnings: Vec<String>,
}

impl From<&IndexResult> for BuildAnswer {
    /// Copies the counts, errors and warnings as they are; `resolution_error` is the error of a resolution a store
    /// error stopped and none when it ran or did not run; `total_ms` is the whole build's time.
    fn from(result: &IndexResult) -> BuildAnswer {
        BuildAnswer {
            success: result.success,
            cancelled: result.cancelled,
            files_discovered: result.files_discovered,
            files_indexed: result.files_indexed,
            files_unsupported: result.files_unsupported,
            files_skipped: result.files_skipped,
            files_errored: result.files_errored,
            nodes_created: result.nodes_created,
            edges_created: result.edges_created,
            references_stored: result.references_stored,
            errors: result.errors.clone(),
            resolution_error: match &result.resolution {
                ResolutionOutcome::Failed { error } => Some(error.clone()),
                ResolutionOutcome::Ran(_) | ResolutionOutcome::NotRun { .. } => None,
            },
            total_ms: result.timings.total_ms,
            warnings: result.warnings.clone(),
        }
    }
}

/// How an `init` ended, tagged by `outcome`: the root already had an index (`alreadyInitialized`, its canonical
/// `root`), or it was built now (`built`, the build's `BuildAnswer`, which may report a build that did not succeed,
/// with `schemalessRebuilt`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum InitAnswer {
    AlreadyInitialized {
        root: String,
    },
    Built {
        build: BuildAnswer,
        /// True when init discarded a database file left without its schema (`has_schemaless_db`) before this build;
        /// the caller can print the fork's warning from it. An answer without it reads as false.
        #[serde(default)]
        schemaless_rebuilt: bool,
    },
}
