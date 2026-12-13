use super::*;

#[test]
fn edge_synthesis() {
    run(&[
        alias_may_name::CASES,
        const_alias::conditional::CASES,
        const_alias::imports::CASES,
        const_alias::functions::CASES,
        const_alias::unbound::CASES,
        const_alias::non_aliases::CASES,
        interface_override_edges::CASES,
        store_synthesis_graph_reads::CASES,
        synthesis_core::passes::CASES,
        synthesis_core::callbacks::CASES,
        synthesis_graph::CASES,
        synthesis_interface::CASES,
        synthesis_interface_cap::CASES,
        synthesis_interface_js::CASES,
        synthesis_refresh::CASES,
        synthesis_store_entry::CASES,
        synthesis_test_request::CASES,
        synthesize_callback_edges::CASES,
        synthesize_store::CASES,
        write_synthesized_edges::integration::CASES,
    ]);
}

#[test]
fn store_context() {
    run(&[
        store_context_base_contracts::CASES,
        store_context_fileexists_groups::disk::CASES,
        store_context_fileexists_groups::known_files::CASES,
        store_context_forget_supertypes::generation::CASES,
        store_context_forget_supertypes::CASES,
        store_context_lexical_root::CASES,
        store_context_new::CASES,
        store_context_profile::CASES,
        store_context_resolution::reads::CASES,
        store_context_resolution::supertypes::CASES,
        store_context_root_target_extends::CASES,
    ]);
}

#[test]
fn store_resolution() {
    run(&[
        parallel_store_outcomes::hierarchy::CASES,
        parallel_store_outcomes::matrix::CASES,
        parallel_store_outcomes::phases::CASES,
        parallel_store_outcomes::transactions::CASES,
        resolve_store_references::integration::CASES,
        resolve_store_references_with_progress::integration::CASES,
        store_in_batch_progress::CASES,
        store_parity::CASES,
        store_refs_in_files::CASES,
    ]);
}
