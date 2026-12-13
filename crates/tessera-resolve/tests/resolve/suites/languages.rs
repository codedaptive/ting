use super::*;

#[test]
fn c_and_cpp_resolution() {
    run(&[
        cpp_declared_type_includer::DECLARED_TYPE_CASES,
        cpp_declared_type_scope::DOCTEST_SCOPE_CASES,
        cpp_declared_type_scope_rits::CASES,
        cpp_includer_angle_sds_rits::CASES,
        cpp_receiver_calls::ROWS,
        cpp_receiver_calls::CASES,
    ]);
}

#[test]
fn cobol_and_cfml() {
    run(&[
        cfml_indexed::CASES,
        cfml_receivers::TYPED_CASES,
        cfml_receivers::UNTYPED_CASES,
        cfml_receivers::CASES,
        promoted_rits::cobol_context_reads::DETECT_ROWS,
        promoted_rits::cobol_context_reads::CASES,
        promoted_rits::cobol_copybook_cics::COPYBOOK_ROWS,
        promoted_rits::cobol_copybook_cics::CICS_ROWS,
        promoted_rits::cobol_sequence::CASES,
    ]);
}

#[test]
fn dotnet_resolution() {
    run(&[
        csharp_interface_overloads::CASES,
        csharp_project_usings::CASES,
        csharp_receivers::CASES,
        promoted_rits::vbnet_edges::CASES,
        promoted_rits::vbnet_negatives::CASES,
        razor_usings::CASES,
        vbnet_projects::CASES,
        vbnet_read_through::CASES,
    ]);
}

#[test]
fn go_resolution() {
    run(&[
        go_method_contains::go_chain_rest::CASES,
        go_method_contains::go_field_chain::CASES,
        go_method_contains::go_local_receivers::CASES,
        go_method_contains::go_package_function_ref::CASES,
        go_method_contains::go_package_qualified::CASES,
        go_method_contains::go_stdlib_package_gate::CASES,
        go_method_contains::CASES,
        go_route_package_gate::CASES,
    ]);
}

#[test]
fn javascript_and_typescript_calls() {
    run(&[
        js_builtin_external_rits::CASES,
        js_default_export_parity_rits::CASES,
        js_import_member_namesake_rits::CASES,
        js_object_literal::ROWS,
        js_object_literal::sfc_and_arkts_holders::ROWS,
        js_over_links::ROWS,
        js_over_links::CASES,
        js_self_target::CASES,
        js_typed_receivers::CASES,
        ts_this_field_bases_rits::CASES,
    ]);
}

#[test]
fn objective_c_resolution() {
    run(&[
        objc_alloc_init_chain_rits::CASES,
        objc_indexed_rits::ported::CASES,
        objc_messages::OBJC_ALLOC_INIT_CHAIN_CASES,
        objc_messages::CASES,
        objc_typed_receiver_rits::CASES,
        objc_typed_receivers::integration::CASES,
    ]);
}

#[test]
fn python_imports_and_calls() {
    run(&[
        promoted_rits::python_imports::CASES,
        promoted_rits::python_members::CASES,
        python_factory_chain::integration::ROWS,
        python_factory_chain_rits::CASES,
        python_fileexists_rits::attr_receivers::CASES,
        python_fileexists_rits::call_shape::CASES,
        python_fileexists_rits::fileexists::CASES,
        python_fileexists_rits::typed_receivers::CASES,
        python_import_chase_rits::CASES,
        python_module_global_rits::CASES,
        python_module_member_rits::CASES,
        python_ref_class_rits::CASES,
    ]);
}

#[test]
fn receiver_lookup() {
    run(&[
        dart_chain_link::CASES,
        dart_import_uri::CASES,
        dart_prefixed_call::CASES,
        kotlin_receivers::CASES,
        member_chains::CASES,
        php_receivers::ROWS,
        ruby_receivers::CASES,
        scala_receivers::CASES,
        type_qualified_call_refs::CASES,
        type_receiver_kinds::CASES,
        untyped_receiver_extracted_rits::CASES,
    ]);
}
