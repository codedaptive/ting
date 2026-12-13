//! One file's final source section; ranges under-report any discarded source and never over-report it.
use tool_explore_notes::ExploreWantedSpan;
use tool_explore_session::ExploreLineRange;
pub struct FileSection {
    pub path: String,
    pub header: String,
    pub language: String,
    pub body: String,
    pub pointer: String,
    pub ranges: Vec<ExploreLineRange>,
    pub covered: Vec<ExploreLineRange>,
    pub fingerprint: String,
    pub wanted: Vec<ExploreWantedSpan>,
    pub clipped: bool,
    pub mode: String,
    pub full_body: String,
    pub full_ranges: Vec<ExploreLineRange>,
    pub full_proof_ranges: Vec<ExploreLineRange>,
    pub delivered_ranges: Vec<ExploreLineRange>,
    pub dedup_saved_chars: usize,
}
