//! Feature tables run independent fixtures. Process, recovery and contention tests also have their own entries.

use crate::*;

#[test]
fn project_build_and_metadata() {
    Cases::run(&[
        build_stamp::cases, index_build_facts::cases, index_read_index_build_facts::cases,
        index_read_index_status_facts::cases, index_status_writes::cases, framework_detect_once::cases,
        frameworks_wiring::cases, index_detection_context::cases,
        index_build_project_index::cases, index_determinism::cases, index_discard_index::cases,
        index_discard_project_index::cases,
    ]);
}

#[test]
fn project_sync() {
    Cases::run(&[
        index_sync_project_index::cases, index_sync_project_with_store::cases, sync_paths_outcomes::cases,
        sync_engine::cases, sync_heal::cases,
        index_module_config_snapshot::cases, sync_module_config::cases, module_config_nested::cases,
    ]);
}

#[test]
fn worktree_discovery_and_changes() {
    Cases::run(&[
        git_hooks_real::cases, locate_repository::cases, worktree_real::cases, changes_since_index::cases,
        overlay_changes::cases, builder_teardown::cases,
        index_discovery_summary::cases, index_pipeline::cases, pascal_includes::cases,
        repo_state_whole_tree_candidates::cases,
        not_indexed_counts::cases, layer_not_indexed_counts::cases, zit_fallback_only_not_indexed::cases,
    ]);
}

#[test]
fn resolution() {
    Cases::run(&[index_resolution::cases, index_resolution::parallel_p3::cases]);
}

#[test]
fn synthesis_and_rebinding() {
    Cases::run(&[
        cold_build_synthesis::cases, sync_const_alias::cases, sync_synthesis::cases,
        sync_synthesis_flag::cases, sync_rebind::cases, sync_rebind_sequence::cases,
    ]);
}

#[test]
fn service_lifetime() {
    if let Ok(role) = std::env::var(crate::stand_in::ROLE) {
        return crate::stand_in::serve(&role);
    }
    Cases::run(&[
        builder_queue::cases, builder_process::cases,
        support_tests::cases, test_child_drop_tests::cases, test_client_drop_tests::cases,
        test_client_start_tests::cases, test_service_thread_drop_tests::cases,
        test_service_thread_finish_tests::cases, test_service_thread_join_tests::cases,
    ]);
}

mod builder;

#[test]
fn scope_digest() {
    Cases::run(&[scope_digest_catch_up::cases, scope_digest_revert::cases, layer_scope_catch_up::cases]);
}

#[test]
fn overlay_catch_up() {
    Cases::run(&[overlay_wire::catch_up]);
}

#[test]
fn overlay_build() {
    Cases::run(&[overlay_engine::cases, overlay_stack::cases, zit_overlay_status::cases]);
}

#[test]
fn overlay_currency() {
    Cases::run(&[overlay_wire::cases]);
}

#[test]
fn job_completion() {
    Cases::run(&[sync_freshness::cases]);
}
