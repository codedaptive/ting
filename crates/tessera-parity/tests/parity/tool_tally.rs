//! Keep skipped answers out of the denominator and unresolved within differences.
/// One tool's counts over a comparison. Each compared answer counts once, as `different` (judged), `known`,
/// `better`, `reported` (not judged) or `equal`; `k28` counts the judged ones with an unresolved tag.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolTally {
    pub tool: String,
    pub compared: usize,
    pub equal: usize,
    pub different: usize,
    pub known: usize,
    pub better: usize,
    pub reported: usize,
    pub skipped: usize,
    pub k28: usize,
}
