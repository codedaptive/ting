// codechi:test rit
//! Integration tests for `::index` over real temp folders: the git
//! hooks and worktree helpers against real git repositories, the cold build of a repository into a store
//! (a multi-language repository read back, `.inc` files read as Pascal or PHP by content or `ccting.json` through
//! a cold build and a sync, resolution of a Swift and TypeScript one in a cold build and a sync,
//! determinism), a job that reads incomplete until its search index holds its rows, and the
//! incremental sync (a synced store against a cold build of the same tree, a wiped row healed by a whole-tree
//! sync, named paths, git state, const aliases a sync links as a cold build does), and the watch-driven sync of an
//! edit, an add and a delete against a cold build, and
//! the builder queue on a real queue file (order, coalescing, recovery after a dropped builder, restart), and the
//! builder service over JSON lines (a second builder in another process that holds nothing until the first lets go,
//! and a maintenance window queued before a sync), the abandoned-index judgement on a killed build, the builder's
//! search sidecar
//! (built beside the index, following a sync, a sidecar failure that stays a warning), and the builder as a process
//! through its client (spawned, restarted after a kill with its roots held again, and its exit once the pipe closes;
//! a cold build parked by `CCTING_BUILDER_COLD_BUILD_DELAY_MS` until a stop ends the wait), and the build stamp a
//! full index writes into a real store (and a cancelled build, an empty one and a sync do not), light build facts
//! read from a store with an undecodable file row, the module config snapshot a cold build stamps and a
//! `tsconfig.json`-only sync reopening the callers its path aliases bind, the index status and framework metadata
//! written by builds and syncs, registry project listing, pinning, unpinning and removal over real record files,
//! detection context's bounded file reads, named-path cancellation, sidecar and partial-git outcomes, and the
//! builder's named-path sync, refusals and foreign-writer contention, its bounded `catchUpLayer` wait and the client's
//! reading of each `catchUpLayer` answer from a stand-in builder, the split not-indexed counts across builds, syncs,
//! folds and layers, a file read only by the fallback walker counted once in not-indexed, worktree teardown
//! maintenance, a worktree's repository located from its `.git` file or the record, the stamped seed nonce and copied-in mark
//! reaching the main file alone.

mod build_stamp;
mod builder_catch_up_layer;
mod builder_client_catch_up_layer;
mod builder_cold_build_delay;
mod builder_hold_folder;
mod builder_index_requests;
mod builder_init_from_sibling;
mod builder_init_git_root;
mod builder_is_abandoned_index;
mod builder_keeps_cut_short_index;
mod builder_preswitch_overlay;
mod builder_process;
mod builder_per_repo_runners;
mod builder_process_support;
mod builder_progress;
mod builder_queue;
mod builder_register_project;
mod builder_register_request;
mod builder_registry;
mod builder_remove_queued;
mod builder_search;
mod builder_seed_from_sibling;
mod builder_service;
mod builder_service_stop;
mod builder_service_support;
mod builder_sibling_indexes;
mod builder_signal;
mod builder_sync_paths;
mod builder_teardown;
mod builder_teardown_support;
mod cargo_workspace_fixture;
mod catch_up_equals_one_index;
mod catch_up_mark_first;
mod catch_up_reach_cases;
mod catch_up_sequences;
mod changes_since_index;
mod cold_build_synthesis;
mod data_folder_gitignore;
mod finish_after_search;
mod fold_no_row_count;
mod framework_detect_once;
mod frameworks_wiring;
mod freshness_killed_jobs;
mod git_hooks_real;
mod index_build_facts;
mod index_build_project_index;
mod index_compact_search;
mod index_detection_context;
mod index_determinism;
mod index_discard_index;
mod index_discard_project_index;
mod index_discovery_summary;
mod index_module_config_snapshot;
mod index_open_hold_search;
mod index_pipeline;
mod index_read_index_build_facts;
mod index_read_index_status_facts;
mod index_resolution;
mod index_settle_search;
mod index_status_writes;
mod index_sync_project_index;
mod index_sync_project_with_store;
mod layer_edit_hides_edges_below;
mod layer_finished_job;
mod layer_not_indexed_counts;
mod layer_scope_catch_up;
mod locate_repository;
mod module_config_nested;
mod not_indexed_counts;
mod overlay_changes;
mod overlay_engine;
mod overlay_layer_synthesis;
mod overlay_resolution_stop;
mod overlay_return_to_base;
mod overlay_stack;
mod overlay_wire;
mod pascal_includes;
mod prepare_graph_copy;
mod remove_files;
mod repo_state_whole_tree_candidates;
mod scope_digest_catch_up;
mod scope_digest_revert;
mod search_rebuild_beside_resolve;
mod seed_catch_up_fold;
mod seed_copied_in_mark;
mod seed_gitignore_standard;
mod seed_stamp_nonce;
mod sidecar_catch_up;
mod support;
mod support_tests;
mod sync_const_alias;
mod sync_engine;
mod sync_freshness;
mod sync_heal;
mod sync_module_config;
mod sync_paths_outcomes;
mod sync_rebind;
mod sync_rebind_sequence;
mod sync_rebind_support;
mod sync_resume_cut_short;
mod sync_synthesis;
mod sync_synthesis_flag;
mod test_child;
mod test_child_drop;
mod test_child_drop_tests;
mod test_client;
mod test_client_drop;
mod test_client_drop_tests;
mod test_client_start;
mod test_client_start_tests;
mod test_service_thread;
mod test_service_thread_drop;
mod test_service_thread_drop_tests;
mod test_service_thread_finish;
mod test_service_thread_finish_tests;
mod test_service_thread_join;
mod test_service_thread_join_tests;
mod watch_sync_after_edits;
mod worktree_real;
mod worker_child;
mod zit_overrun_ends_only_its_worker;
mod zit_killed_worker_releases_its_reservation;
mod zit_fallback_only_not_indexed;
mod zit_graph_jobs;
mod zit_builder_process_takeover;
mod zit_cold_reservation_released;
mod zit_layers_of_one_repo_run_together;
mod zit_overlay_status;
mod zit_own_layer_chain;
mod zit_register_no_wait;
mod zit_joined_read_own_deadline;
mod zit_lineage_ceiling;
mod zit_required_chain;
mod zit_watch_gate;
mod zit_status_while_builder_starts;
mod zit_sparse_pending_count;
mod zit_sparse_left_out_paths;
mod zit_sparse_held_rows;
mod zit_layer_retry_and_failed_base;
mod zit_layer_catch_up_after_base_job;
mod zit_layer_over_unbuilt_base;
mod zit_layer_wait_does_not_hold_builder;
mod zit_layer_builds_while_base_written;
mod zit_manifest_scoped_requeue;
mod zit_format_rebuild_beside;
mod zit_old_format_index_rebuild;
mod zit_old_format_overlay_rebuild;
mod zit_search_counts_fill;
mod zit_overlay_build_requests;
mod zit_overlay_holding_full_index;
mod zit_failed_hold_retry;
mod zit_sync_root_behind;
mod zit_sync_follows_replaced_hold;
mod zit_sync_waiting_overlay;
