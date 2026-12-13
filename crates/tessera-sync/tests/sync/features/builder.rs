//! The builder requests and their effects on disk.

use crate::*;

#[test]
fn builder_folders() {
    Cases::run(&[builder_hold_folder::cases, builder_progress::cases, builder_sync_paths::cases]);
}

#[test]
fn builder_requests() {
    Cases::run(&[builder_index_requests::cases, builder_init_git_root::cases]);
}

#[test]
fn builder_registration() {
    Cases::run(&[builder_register_project::cases, builder_registry::cases, builder_register_request::nested]);
}

#[test]
fn seeded_registration() {
    Cases::run(&[builder_register_request::cases, builder_register_project::seeded]);
}

#[test]
fn builder_layers() {
    Cases::run(&[builder_catch_up_layer::cases, builder_client_catch_up_layer::cases]);
}

#[test]
fn builder_search() {
    Cases::run(&[
        builder_search::cases, index_compact_search::cases, index_open_hold_search::cases,
        index_settle_search::cases, search_rebuild_beside_resolve::cases,
        sidecar_catch_up::cases, finish_after_search::cases,
    ]);
}

#[test]
fn builder_seed() {
    Cases::run(&[
        builder_seed_from_sibling::cases, seed_gitignore_standard::cases, sidecar_catch_up::seeded,
    ]);
}

#[test]
fn sibling_eligibility() {
    Cases::run(&[
        builder_seed_from_sibling::eligibility, builder_is_abandoned_index::cases,
        builder_keeps_cut_short_index::cases, builder_sibling_indexes::cases, seed_stamp_nonce::cases,
    ]);
}

#[test]
fn seed_reconciliation() {
    Cases::run(&[seed_catch_up_fold::cases, seed_copied_in_mark::cases, fold_no_row_count::cases]);
}
