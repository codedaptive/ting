//! `ProjectIndexError`: a store failure plus diagnostics from settling its search sidecar.

use ::store_kit::StoreError;

/// A failed project build or sync. The original store error stays available for contention classification;
/// warnings report a failed sidecar discard during error settlement, without replacing the primary error.
#[derive(Debug)]
pub struct ProjectIndexError {
    pub error: StoreError,
    pub warnings: Vec<String>,
}
