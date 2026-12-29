mod append_frameworks;
mod bundle_writes;
mod bundle_writes_for_store;
mod cold_build_slots;
mod cold_graph;
mod cold_graph_from_bundles;
mod cold_hold;
mod cold_in_memory_fits;
mod cold_peak_bytes;
mod cold_reservation_guard;
mod cold_reservations;
mod cold_resolve;
mod cold_resolve_failed_outcome;
mod cold_resolve_workers;
mod cold_route;
mod cold_search_nodes;
mod count_bundle;
mod detect_framework_names_stamped;
mod detection_context;
mod detection_context_framework_names;
mod detection_context_new;
mod detection_context_probed;
mod detection_context_resolution_context;
mod elapsed_ms;
mod estimate_cold_scan_peak_bytes;
mod extract_batch_size;
mod extract_from_source;
mod extract_one;
mod extract_one_with;
mod file_bundle;
mod file_outcome;
mod fill_pending_search_counts;
mod finish_index_build;
mod flush_bundles;
mod framework_reference;
mod framework_view;
mod framework_warnings;
mod frameworks_named;
mod frameworks_not_read;
mod index_options;
mod index_phase;
mod index_phase_label;
mod index_phase_progress_name;
mod index_pool_events;
mod index_progress;
mod index_repo;
mod index_repo_seamed;
#[cfg(any(test, feature = "test-support"))]
mod index_repo_with_memory;
mod index_repo_with;
mod index_result;
mod index_seams;
mod index_seams_default;
mod index_state_value;
mod index_timings;
mod kernel_error_entry;
mod kernel_error_outcome;
mod left_out_batch;
mod left_out_batch_file_source;
mod link_after_write;
mod link_and_prune;
mod link_cold_in_memory;
mod link_extraction;
mod marker_stamp;
mod new_index_result;
mod not_indexed_pairs;
mod not_indexed_removed_keys;
mod now_ms;
mod parallel_resolve_for;
mod parallel_resolve_from_env;
mod parse_budget;
mod parse_timeout_entry;
mod pick_cold_route;
mod pool_shape;
mod pool_stack_bytes;
mod read_error_entry;
mod rebuild_search_beside;
mod rebuild_search_beside_nodes;
mod recorded_bundle;
mod recorded_frameworks;
mod resolution_outcome;
mod resolve_scoped_step;
mod resolve_step;
mod resolve_workers_from_env;
mod result_outcome;
mod run_extraction_pool;
mod run_frameworks;
mod scan_beside;
mod scan_index_paths;
mod scanned_bytes;
mod stamp_frameworks;
mod stamp_index_build;
mod stamp_index_state;
mod stamp_indexed_frameworks;
mod stamp_module_config_snapshot;
mod stat_markers;
mod summarize_scan_skips;
mod synthesis_step;
mod timed_out_bundle;
mod unrecorded_bundle;
mod unsupported_extension_count;
mod watched;
mod with_bundle_batch;
mod with_cancel_mirror;
mod with_cancel_mirror_waiting;
mod with_framework_view;
mod write_bundles;
mod write_bundles_for;
#[cfg(any(test, feature = "test-support"))]
pub use index_repo_with_memory::index_repo_with_memory;
pub use cold_build_slots::COLD_BUILD_SLOTS;
pub use cold_reservations::ColdReservations;
pub use {
    extract_one::extract_one, file_bundle::FileBundle, file_outcome::FileOutcome,
    fill_pending_search_counts::fill_pending_search_counts, index_options::IndexOptions,
    index_phase::IndexPhase, index_progress::IndexProgress, index_repo::index_repo, index_result::IndexResult,
    index_state_value::index_state_value, index_timings::IndexTimings, kernel_error_entry::kernel_error_entry,
    new_index_result::new_index_result, now_ms::now_ms, resolution_outcome::ResolutionOutcome,
    run_extraction_pool::run_extraction_pool, unsupported_extension_count::UnsupportedExtensionCount,
    write_bundles::write_bundles,
};
pub(crate) use index_repo_seamed::index_repo_seamed;
pub(crate) use index_seams::IndexSeams;
pub(crate) use {
    count_bundle::count_bundle, detect_framework_names_stamped::detect_framework_names_stamped,
    elapsed_ms::elapsed_ms, framework_view::FrameworkView, marker_stamp::MarkerStamp, stat_markers::stat_markers,
    extract_one_with::extract_one_with, flush_bundles::flush_bundles,
    frameworks_named::frameworks_named, not_indexed_pairs::not_indexed_pairs,
    not_indexed_removed_keys::NOT_INDEXED_REMOVED_KEYS, pool_shape::pool_shape,
    parse_budget::parse_budget, parse_timeout_entry::parse_timeout_entry,
    parallel_resolve_for::parallel_resolve_for, parallel_resolve_from_env::parallel_resolve_from_env,
    framework_warnings::framework_warnings, run_frameworks::run_frameworks,
    resolve_workers_from_env::resolve_workers_from_env,
    resolve_scoped_step::resolve_scoped_step, resolve_step::resolve_step, stamp_index_build::stamp_index_build,
    stamp_index_state::stamp_index_state, stamp_indexed_frameworks::stamp_indexed_frameworks,
    stamp_module_config_snapshot::stamp_module_config_snapshot,
    watched::{run_watched_pool, PoolClock, PoolEvents, SystemClock}, with_bundle_batch::with_bundle_batch,
    with_cancel_mirror::with_cancel_mirror, with_cancel_mirror_waiting::with_cancel_mirror_waiting,
    with_framework_view::with_framework_view,
};
#[cfg(not(feature = "test-support"))]
pub(crate) use detection_context::DetectionContext;
#[cfg(feature = "test-support")]
pub use detection_context::DetectionContext;
#[cfg(test)]
mod counting_vcs_test_support;
#[cfg(test)]
mod index_test_support;
#[cfg(test)]
mod cold_graph_from_bundles_tests;
#[cfg(test)]
mod cold_hold_tests;
#[cfg(test)]
mod cold_in_memory_fits_tests;
#[cfg(test)]
mod cold_resolve_failed_outcome_tests;
#[cfg(test)]
mod cold_resolve_workers_tests;
#[cfg(test)]
mod cold_search_nodes_tests;
#[cfg(test)]
mod count_bundle_tests;
#[cfg(test)]
mod elapsed_ms_tests;
#[cfg(test)]
mod estimate_cold_scan_peak_bytes_tests;
#[cfg(test)]
mod extract_batch_size_tests;
#[cfg(test)]
mod extract_one_tests;
#[cfg(test)]
mod extract_one_with_tests;
#[cfg(test)]
mod finish_index_build_tests;
#[cfg(test)]
mod fill_pending_search_counts_tests;
#[cfg(test)]
mod flush_bundles_tests;
#[cfg(test)]
mod index_options_tests;
#[cfg(test)]
mod index_options_default_tests;
#[cfg(test)]
mod index_phase_label_tests;
#[cfg(test)]
mod index_phase_progress_name_tests;
#[cfg(test)]
mod index_repo_tests;
#[cfg(test)]
mod index_repo_with_memory_tests;
#[cfg(test)]
mod index_repo_with_tests;
#[cfg(test)]
mod index_repo_with_window_tests;
#[cfg(test)]
mod index_seams_default_tests;
#[cfg(test)]
mod kernel_error_entry_tests;
#[cfg(test)]
mod left_out_batch_tests;
#[cfg(test)]
mod link_and_prune_tests;
#[cfg(test)]
mod new_index_result_tests;
#[cfg(test)]
mod not_indexed_pairs_tests;
#[cfg(test)]
mod now_ms_tests;
#[cfg(test)]
mod pool_shape_tests;
#[cfg(test)]
mod parallel_resolve_for_tests;
#[cfg(test)]
mod parallel_resolve_from_env_tests;
#[cfg(test)]
mod resolve_workers_from_env_tests;
#[cfg(test)]
mod resolve_scoped_step_tests;
#[cfg(test)]
mod resolve_step_tests;
#[cfg(test)]
mod stamp_index_build_tests;
#[cfg(test)]
mod stamp_index_state_tests;
#[cfg(test)]
mod stamp_indexed_frameworks_tests;
#[cfg(test)]
mod stamp_frameworks_tests;
#[cfg(test)]
mod stat_markers_tests;
#[cfg(test)]
mod index_state_value_tests;
#[cfg(test)]
mod synthesis_step_tests;
#[cfg(test)]
mod result_outcome_tests;
#[cfg(test)]
mod run_extraction_pool_tests;
#[cfg(test)]
mod run_frameworks_tests;
#[cfg(test)]
mod scan_beside_tests;
#[cfg(test)]
mod scan_index_paths_tests;
#[cfg(test)]
mod summarize_scan_skips_tests;
#[cfg(test)]
mod with_cancel_mirror_tests;
#[cfg(test)]
mod with_cancel_mirror_waiting_tests;
#[cfg(test)]
mod with_framework_view_tests;
#[cfg(test)]
mod with_framework_view_top_unread_tests;
#[cfg(test)]
mod marker_stamp_tests;
#[cfg(test)]
mod with_bundle_batch_tests;
#[cfg(test)]
mod write_bundles_tests;
#[cfg(test)]
mod write_bundles_for_tests;
#[cfg(test)]
mod detect_framework_names_stamped_tests;
#[cfg(test)]
mod detection_context_tests;
#[cfg(test)]
mod detection_context_framework_names_tests;
#[cfg(test)]
mod detection_context_new_tests;
#[cfg(test)]
mod detection_context_probed_tests;
#[cfg(test)]
mod detection_context_resolution_context_tests;
#[cfg(test)]
mod framework_warnings_tests;
#[cfg(test)]
mod frameworks_named_tests;
#[cfg(test)]
mod kernel_error_outcome_tests;
#[cfg(test)]
mod read_error_entry_tests;
#[cfg(test)]
mod rebuild_search_beside_tests;
#[cfg(test)]
mod recorded_bundle_tests;
#[cfg(test)]
mod recorded_frameworks_tests;
#[cfg(test)]
mod unrecorded_bundle_tests;
#[cfg(test)]
mod framework_reference_tests;
#[cfg(test)]
mod append_frameworks_tests;
#[cfg(test)]
mod extract_from_source_tests;
#[cfg(test)]
mod parse_budget_tests;
#[cfg(test)]
mod parse_timeout_entry_tests;
#[cfg(test)]
mod pick_cold_route_tests;
#[cfg(test)]
mod index_pool_events_tests;
#[cfg(test)]
mod timed_out_bundle_tests;
