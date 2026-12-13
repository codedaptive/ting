//! Synthesis graph for reference resolution.

mod enclosing_fn;
mod is_manual_mock_hidden_from;
mod is_manual_mock_path;
mod make_line_at;
mod max_callbacks_per_channel;
mod staged_synthesis_graph;
mod store_synthesis_graph;
mod store_synthesis_graph_new;
mod store_synthesis_graph_reads;
mod synth_pass;
mod synthesis_graph;
mod synthesis_pending_key;

pub use enclosing_fn::enclosing_fn;
pub use is_manual_mock_hidden_from::is_manual_mock_hidden_from;
pub use is_manual_mock_path::is_manual_mock_path;
pub use make_line_at::make_line_at;
pub use max_callbacks_per_channel::MAX_CALLBACKS_PER_CHANNEL;
pub use staged_synthesis_graph::StagedSynthesisGraph;
pub use store_synthesis_graph::StoreSynthesisGraph;
pub use synth_pass::SynthPass;
pub use synthesis_graph::SynthesisGraph;
pub use synthesis_pending_key::SYNTHESIS_PENDING_KEY;

/// Shared checks for the read views used by resolution.
#[cfg(feature = "contracts")]
#[path = "../tests/checks/mod.rs"]
pub mod contract;
