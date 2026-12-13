use super::suspects_format::SuspectsFormat;

/// The checked arguments of one `suspects` call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspectsArgs {
    pub project_path: Option<String>,
    /// `None` lists every target ("all").
    pub limit: Option<u64>,
    pub max_edges_per_target: u64,
    pub format: SuspectsFormat,
}
