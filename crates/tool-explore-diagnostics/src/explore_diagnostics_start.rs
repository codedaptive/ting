//! Parse the per-call debug setting before allocating any diagnostic state.
use crate::{DiagnosticSink, ExploreDiagnostics, ExploreOutputBudget};
impl ExploreDiagnostics {
    /// `raw` is the current CCTING_EXPLORE_DEBUG value, supplied per call so tests need no global env changes.
    pub fn start(
        raw: Option<&str>,
        query: &str,
        project_root: &str,
        budget: ExploreOutputBudget,
        max_files: usize,
        indexed_file_count: usize,
    ) -> Option<Self> {
        let raw = raw?.trim();
        let sink = match raw.to_ascii_lowercase().as_str() {
            "" | "0" | "false" | "off" | "no" => return None,
            "1" | "true" | "on" | "yes" | "stderr" => DiagnosticSink::Table,
            "json" => DiagnosticSink::Json,
            _ => DiagnosticSink::File(raw.into()),
        };
        Some(Self {
            sink,
            query: query.into(),
            project_root: project_root.into(),
            budget,
            max_files: max_files.into(),
            indexed_file_count,
            files: Vec::new(),
            stages: [0; 4],
            score_floor: 0.0,
            max_graph: 0.0,
            graph_gate_threshold: 0.0,
            graph_gate_applied: false,
            note: None,
            session: None,
            alloc_pool: 0,
            alloc_cliff_at: 0.0,
            alloc_cliffed: Vec::new(),
        })
    }
}
