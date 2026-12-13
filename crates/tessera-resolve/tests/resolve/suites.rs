//! Run each feature independently. The module tables retain the original named scenarios.

use super::*;
use runner::run;

mod frameworks;
mod languages;
mod rust;
mod store;

#[test]
fn name_matching_and_confidence() {
    run(&[
        case_insensitive_names::CASES,
        cross_file_visibility::CASES,
        fuzzy_matching::CASES,
        confidence_table::frameworks::CASES,
        confidence_table::function_refs::CASES,
        confidence_table::go::CASES,
        confidence_table::imports::CASES,
        confidence_table::names::CASES,
        confidence_table::pascal_vbnet_swift::CASES,
        confidence_table::receivers::CASES,
        confidence_table::rust::CASES,
    ]);
}

/// Previously ignored fork and kernel expectations. An ignored test produces no
/// verdict in cjin, so register these only when checking known differences.
#[cfg_attr(feature = "known-differences", test)]
#[cfg_attr(not(feature = "known-differences"), allow(dead_code))]
fn known_differences() {
    run(&[
        cfml_indexed::IGNORED,
        python_fileexists_rits::typed_receivers::IGNORED,
        rust_receivers_crate_path_calls::IGNORED,
        rust_receivers_impl_in_fn_body::IGNORED,
        rust_trait_scope_glob::IGNORED,
        rust_unicode_scope::IGNORED,
        swift_composition_continuation::IGNORED,
        swift_external_member_ref::IGNORED,
        swift_qualified_inheritance::IGNORED,
        swift_static_calls::IGNORED,
        vbnet_read_through::IGNORED,
    ]);
}

#[test]
fn imports_exports_and_project_config() {
    run(&[
        commonjs::CASES,
        default_imports::CASES,
        export_bindings::CASES,
        named_re_exports::CASES,
        re_export_chains::CASES,
        aliases::CASES,
        base_url_apps::CASES,
        catch_all::CASES,
        config_supertypes_rits::js_super_calls::CASES,
        config_supertypes_rits::module_config::CASES,
        config_supertypes_rits::supertypes::CASES,
        file_path_extracted_rits::CASES,
        path_spelling::CASES,
        project_config_per_call::CASES,
        workspace_entries::manifests::CASES,
        workspace_entries::source_tree::CASES,
        workspace_nested::CASES,
    ]);
}
