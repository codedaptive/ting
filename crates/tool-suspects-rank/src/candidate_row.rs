//! `CandidateRow`: one name-only call edge with its caller and target (built by `candidate_rows`
//! for each row of the fork's `CANDIDATE_SQL`).

/// A candidate edge as the ranking reads it. Languages and kinds are the fork's strings (`"rust"`, `"swift"`,
/// `"method"`); `confidence` is already a number (a missing one is 1), as the fork's `Number(row.confidence)` makes it.
#[derive(Debug, Clone, PartialEq)]
pub struct CandidateRow {
    pub caller_id: String,
    pub caller_name: String,
    pub caller_file: String,
    pub caller_language: String,
    pub line: Option<u32>,
    pub ref_name: Option<String>,
    pub resolved_by: String,
    pub confidence: f64,
    pub target_id: String,
    pub target_name: String,
    pub target_qualified_name: String,
    pub target_kind: String,
    pub target_file: String,
    pub target_line: u32,
    pub target_language: String,
}
