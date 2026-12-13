//! One call's observational instrument. No instrument exists when disabled.
use crate::{DiagnosticSink, ExploreDiagnosticFile, ExploreOutputBudget};
use serde_json::{Number, Value};
pub struct ExploreDiagnostics {
    pub(super) sink: DiagnosticSink,
    pub(super) query: String,
    pub(super) project_root: String,
    pub(super) budget: ExploreOutputBudget,
    pub(super) max_files: Number,
    pub(super) indexed_file_count: usize,
    pub(super) files: Vec<ExploreDiagnosticFile>,
    pub(super) stages: [usize; 4],
    pub(super) score_floor: f64,
    pub(super) max_graph: f64,
    pub(super) graph_gate_threshold: f64,
    pub(super) graph_gate_applied: bool,
    pub(super) note: Option<String>,
    pub(super) session: Option<Value>,
    pub(super) alloc_pool: usize,
    pub(super) alloc_cliff_at: f64,
    pub(super) alloc_cliffed: Vec<String>,
}
