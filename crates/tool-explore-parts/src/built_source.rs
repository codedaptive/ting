//! A selected source render before folding a tiny dedup remainder and constructing its pointer.
use tool_explore_notes::ExploreWantedSpan;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::SourcePart;
pub struct BuiltSource {
    pub header: String,
    pub parts: Vec<SourcePart>,
    pub body: String,
    pub covered: Vec<ExploreLineRange>,
    pub wanted: Vec<ExploreWantedSpan>,
    pub clipped: bool,
    pub mode: String,
    pub full_body: String,
    pub full_ranges: Vec<ExploreLineRange>,
    pub full_proof_ranges: Vec<ExploreLineRange>,
}
