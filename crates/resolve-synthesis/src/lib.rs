//! Synthesis for reference resolution.

mod file_opens_synthesis;
mod has_synthesis_pattern;
mod refresh_synthesis;
mod synth_passes;
mod synthesis_due;
mod synthesis_inputs;
mod synthesize_callback_edges;
mod synthesize_store;
mod write_synthesized_edges;

pub use file_opens_synthesis::file_opens_synthesis;
pub use has_synthesis_pattern::has_synthesis_pattern;
pub use refresh_synthesis::refresh_synthesis;
pub use synth_passes::synth_passes;
pub use synthesis_due::synthesis_due;
pub use synthesis_inputs::synthesis_inputs;
pub use synthesize_callback_edges::synthesize_callback_edges;
pub use synthesize_store::synthesize_store;
pub use write_synthesized_edges::write_synthesized_edges;
