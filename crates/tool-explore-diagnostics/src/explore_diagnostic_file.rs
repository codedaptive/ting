//! A candidate's allocation and delivered-source measurements.
use crate::ExploreCandidateMeta;
use serde::Serialize;
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploreDiagnosticFile {
    pub path: String,
    #[serde(flatten)]
    pub meta: ExploreCandidateMeta,
    pub allowance: Option<usize>,
    pub spendable: Option<usize>,
    pub funded: Option<usize>,
    pub render: Option<String>,
    pub skipped: Option<String>,
    pub clipped: bool,
    pub dedup_saved_chars: usize,
    pub dedup_covered: Vec<[u32; 2]>,
    pub emitted_chars: usize,
    pub final_chars: usize,
    pub share: f64,
    pub allocated_share: f64,
}
