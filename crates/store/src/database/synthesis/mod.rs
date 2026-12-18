mod has_synthesized_edges_touching_file;
pub(super) mod is_synthesized;
mod replace_synthesized_edges;
mod replace_synthesized_edges_at;
mod replace_synthesized_rows;
mod synthesis_replace_report;
mod synthesized_edges;
mod was_synthesis_input;
pub use synthesis_replace_report::SynthesisReplaceReport;
#[cfg(test)]
mod is_synthesized_tests;
