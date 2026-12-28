mod database_open_error;
#[cfg(test)]
mod database_open_error_tests;
mod index_stat;
mod indexed_project_context_segment_seeds;
mod indexed_project_segment_matches;
mod segment_match;
pub use segment_match::SegmentMatch;
mod indexed_project_indexed_word_matches;
mod indexed_project_unseen_explore_names;
mod indexed_project_explore_miss_diagnostics;
mod explore_miss_diagnostics;
pub(crate) use explore_miss_diagnostics::ExploreMissDiagnostics;
mod indexed_project;
mod indexed_project_catalog;
#[cfg(test)]
mod indexed_project_catalog_tests;
mod indexed_project_read_probe;
mod search_lease;
mod search_lease_deref;
mod search_lease_deref_mut;
mod search_lease_drop;
mod shared_search_pool;
mod store_bracket_mark;
pub use search_lease::SearchLease;
mod indexed_project_close;
mod indexed_project_context_exact_matches;
#[cfg(test)]
mod indexed_project_context_exact_matches_tests;
mod indexed_project_db_path;
mod indexed_project_deprioritized_paths;
#[cfg(test)]
mod indexed_project_deprioritized_paths_tests;
mod indexed_project_file_source;
mod indexed_project_file_source_arc;
mod indexed_project_graph;
mod indexed_project_has_base;
mod indexed_project_layer_view;
mod layer_view;
mod indexed_project_open;
mod indexed_project_open_at;
mod indexed_project_open_in;
mod indexed_project_open_overlay;
mod indexed_project_open_overlay_at;
#[cfg(test)]
mod integration;
mod indexed_project_open_overlay_in;
mod indexed_project_over_own_layer;
mod indexed_project_project_name_tokens;
mod indexed_project_read_state;
mod indexed_project_read_state_counted;
mod indexed_project_stale_layer_states;
#[cfg(test)]
mod indexed_project_project_name_tokens_tests;
mod indexed_project_opened_stat;
mod indexed_project_root;
mod indexed_project_search;
mod indexed_project_search_sidecar_present;
#[cfg(test)]
mod indexed_project_search_sidecar_present_tests;
mod indexed_project_search_nodes;
mod indexed_project_search_nodes_limited;
mod indexed_project_search_nodes_js_limit;
mod indexed_project_search_nodes_js_limit_raw_kind;
mod indexed_project_symbol_lookup;
pub mod open_indexed_project;
pub mod open_indexed_project_in;
pub mod open_indexed_project_over;
pub mod open_indexed_project_over_in;
pub mod open_indexed_project_over_own_layer;
pub mod stat_index;
mod status_lineage;
mod status_lineage_graph;
mod status_lineage_pin;
mod status_lineage_step;
pub mod with_indexed_project;
pub use index_stat::IndexStat;
pub use indexed_project::IndexedProject;
pub use open_indexed_project::open_indexed_project;
pub use open_indexed_project_in::open_indexed_project_in;
pub use open_indexed_project_over::open_indexed_project_over;
pub use open_indexed_project_over_in::open_indexed_project_over_in;
pub use open_indexed_project_over_own_layer::open_indexed_project_over_own_layer;
pub use stat_index::stat_index;
pub use status_lineage::StatusLineage;
pub use status_lineage_graph::StatusLineageGraph;
pub use status_lineage_pin::StatusLineagePin;
pub use status_lineage_step::StatusLineageStep;
pub use with_indexed_project::with_indexed_project;
#[cfg(any(test, feature = "test-support"))]
pub mod test_project;
#[cfg(any(test, feature = "test-support"))]
mod indexed_project_pooled_search_readers;
#[cfg(any(test, feature = "test-support"))]
mod indexed_project_with_file_source;
#[cfg(test)]
mod indexed_project_db_path_tests;
#[cfg(test)]
mod indexed_project_open_tests;
#[cfg(test)]
mod indexed_project_opened_stat_tests;
#[cfg(test)]
mod indexed_project_root_tests;
#[cfg(test)]
mod indexed_project_file_source_tests;
#[cfg(test)]
mod indexed_project_file_source_arc_tests;
#[cfg(test)]
mod indexed_project_search_nodes_tests;
#[cfg(test)]
mod indexed_project_search_tests;
#[cfg(test)]
mod stat_index_tests;
#[cfg(test)]
mod with_indexed_project_tests;
#[cfg(test)]
mod indexed_project_indexed_word_matches_tests;
#[cfg(test)]
mod indexed_project_segment_matches_tests;
#[cfg(test)]
mod indexed_project_search_nodes_js_limit_tests;
#[cfg(test)]
mod indexed_project_search_nodes_limited_tests;
#[cfg(test)]
mod store_bracket_mark_tests;
