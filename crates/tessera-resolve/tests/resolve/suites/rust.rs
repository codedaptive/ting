use super::*;

#[test]
fn cargo_workspaces() {
    run(&[
        frameworks_cargo_grammar::CASES,
        frameworks_cargo_patterns::CASES,
        frameworks_cargo_walk::CASES,
    ]);
}

#[test]
fn rust_receivers() {
    run(&[
        rust_receiver_readers::CASES,
        rust_receivers_as_mut_chains::CASES,
        rust_receivers_assoc_qualified_self::CASES,
        rust_receivers_crate_path_calls::CASES,
        rust_receivers_declared_type_scope::CASES,
        rust_receivers_enum_assoc_fn::CASES,
        rust_receivers_foreign_impl_calls::CASES,
        rust_receivers_generic_bound_paths::CASES,
        rust_receivers_impl_in_fn_body::CASES,
        rust_receivers_loop_tuple_field_types::CASES,
        rust_receivers_method_value_types::CASES,
        rust_receivers_receiver_chains::CASES,
        rust_receivers_self_associated_type::CASES,
        rust_receivers_self_field_types::CASES,
        rust_receivers_self_owner::CASES,
        rust_receivers_self_path_calls::CASES,
        rust_receivers_turbofish_calls::CASES,
        rust_receivers_typed_receivers::CASES,
        rust_receivers_utf16_receivers::CASES,
        rust_receivers_wrapped_self_calls::CASES,
        rust_receivers_written_receivers::CASES,
        rust_value_readers_assoc::CASES,
        rust_value_readers_clone::CASES,
        rust_value_readers_paths::CASES,
    ]);
}

#[test]
fn rust_scope_and_paths() {
    run(&[
        rust_associated_item_scope::CASES,
        rust_collapsed_self_call::CASES,
        rust_crate_path_calls::CASES,
        rust_crate_roots::CASES,
        rust_enum_variant_reference::CASES,
        rust_glob_use_items::CASES,
        rust_lexical_scope::CASES,
        rust_lib_name::CASES,
        rust_lowercase_module_path::CASES,
        rust_module_path_call::CASES,
        rust_path_claim_rits::CASES,
        rust_path_claim_visibility::CASES,
        rust_path_same_file::CASES,
        rust_prelude_scope::CASES,
        rust_private_item_scope::CASES,
        rust_review_regressions::CASES,
        rust_shared_routing::chains::CASES,
        rust_shared_routing::method_names::CASES,
        rust_shared_routing::bindings::CASES,
        rust_trait_scope_glob::CASES,
        rust_type_scope::CASES,
        rust_unicode_scope::CASES,
        rust_use_call::CASES,
        rust_use_path_module::CASES,
        rust_use_scopes::CASES,
        xiu_module_path::CASES,
    ]);
}
