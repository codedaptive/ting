mod has_synthesized_edges_touching_file;
pub(super) mod is_synthesized;
mod read_synth_touch_cache;
mod replace_synthesized_edges;
mod replace_synthesized_edges_at;
mod replace_synthesized_rows;
mod store_synth_touch_cache;
mod synth_touch_cache;
mod synth_touch_cache_registered_in;
mod synthesis_replace_report;
mod synthesized_edges;
mod was_synthesis_input;
pub(super) use synth_touch_cache::SynthTouchCache;
pub use synthesis_replace_report::SynthesisReplaceReport;
#[cfg(test)]
mod has_synthesized_edges_touching_file_tests;
#[cfg(test)]
mod is_synthesized_tests;
#[cfg(test)]
mod replace_synthesized_edges_at_tests;
#[cfg(test)]
mod replace_synthesized_edges_tests;
#[cfg(test)]
mod synthesized_edges_tests;
#[cfg(test)]
mod was_synthesis_input_tests;
#[cfg(test)]
mod read_synth_touch_cache_tests;
#[cfg(test)]
mod store_synth_touch_cache_tests;
#[cfg(test)]
mod synth_touch_cache_registered_in_tests;
