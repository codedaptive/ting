use super::{GrepGroup, GrepSaved};
use ::tool_support::text_search::GrepTruncated;

/// Port of grep-core.ts `GrepResult`: one grep call's groups and counts. Plain data; its JSON is written by
/// `grep_result_json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrepResult {
    pub pattern: String,
    pub files_searched: usize,
    pub total_hits: usize,
    pub groups: Vec<GrepGroup>,
    pub truncated: GrepTruncated,
    pub saved: Option<GrepSaved>,
    pub strict: bool,
}
