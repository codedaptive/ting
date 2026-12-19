#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ColdResolvedReport {
    pub nodes: usize,
    pub nodes_skipped: usize,
    pub extracted_edges: usize,
    pub resolved_edges: usize,
    pub resolved_duplicate_edges: usize,
    pub failed_references: usize,
    pub files: usize,
}
