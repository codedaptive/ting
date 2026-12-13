//! Adaptive budgets stay below the host's inline tool-result ceiling.
use crate::ExploreOutputBudget;
pub fn get_explore_output_budget(file_count: usize) -> ExploreOutputBudget {
    let (total, files, per_file, gap, symbols, edges) = match file_count {
        0..150 => (13000, 4, 3800, 7, 5, 4),
        150..500 => (18000, 5, 3800, 8, 6, 6),
        500..5000 => (24000, 8, 6500, 12, 10, 10),
        _ => (24000, 8, 7000, 15, 15, 15),
    };
    let meta = file_count >= 500;
    ExploreOutputBudget {
        max_output_chars: total,
        default_max_files: files,
        max_chars_per_file: per_file,
        gap_threshold: gap,
        max_symbols_in_file_header: symbols,
        max_edges_per_relationship_kind: edges,
        include_relationships: meta,
        include_additional_files: meta,
        include_completeness_signal: meta,
        include_budget_note: meta,
    }
}
