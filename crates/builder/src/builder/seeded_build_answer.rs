use super::BuildAnswer;
use ::store::GraphCounts;

pub(super) fn seeded_build_answer(counts: &GraphCounts, total_ms: f64) -> BuildAnswer {
    BuildAnswer {
        success: true,
        cancelled: false,
        files_discovered: counts.files,
        files_indexed: counts.files,
        files_unsupported: 0,
        files_skipped: 0,
        files_errored: 0,
        nodes_created: counts.nodes,
        edges_created: counts.edges,
        references_stored: 0,
        errors: Vec::new(),
        resolution_error: None,
        total_ms,
        warnings: Vec::new(),
    }
}
