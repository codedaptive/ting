//! `SuspectOptions`: how many targets, and edges per target, the ranking keeps (fork `SuspectOptions`).

/// Caps on the ranking. The fork's `isStdMethod` option is `SuspectFacts::is_std_method` here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuspectOptions {
    /// Most targets returned; `None` returns every target.
    pub limit: Option<usize>,
    /// Most edges listed per target; `Suspect::edge_count` still counts all of them.
    pub max_edges_per_target: usize,
}

/// The fork's `DEFAULT_MAX_EDGES_PER_TARGET`.
const DEFAULT_MAX_EDGES_PER_TARGET: usize = 5;

impl Default for SuspectOptions {
    /// No target limit and five edges per target.
    fn default() -> Self {
        SuspectOptions { limit: None, max_edges_per_target: DEFAULT_MAX_EDGES_PER_TARGET }
    }
}
