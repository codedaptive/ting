//! The per-language candidate filters of exact-name matching (fork `name-matcher.ts:14501-14687`, the JS local-binding
//! rule `13977-14172`; the ObjC type pool `:14693`; CFML's component scope `:8762-8853`).

mod cfml_chain;
mod cfml_component_files;
mod cfml_exact_name_filter;
mod dotnet_type_position_filter;
mod esm_export_list;
mod exact_name_filter;
mod fits_bare_python_call;
mod has_cjs_export;
mod has_esm_export;
mod has_import_statement;
mod has_match;
mod has_no_receiver_on_line;
mod is_bare_php_call;
mod is_bare_python_call;
mod is_bare_r_call;
mod is_cfml_method_in_scope;
mod is_cross_file_reachable;
mod is_define_constant;
mod is_esm_family;
mod is_js_locally_bound;
mod is_js_regex_word_at;
mod js_balanced_group;
mod js_declares;
mod js_has_parameter;
mod js_keyword_sites;
mod js_name_at;
mod js_parameter_binds;
mod js_parameter_parts;
mod is_objc_declared_type_ref;
mod is_python_import_alias;
mod is_python_locally_bound;
mod is_python_name_imported_from_outside;
mod is_python_project_module;
mod is_receiver_less_at;
mod is_receiver_less_call;
mod is_sealed_module;
mod is_unexported_module_binding;
mod objc_declared_type_pool;
mod opens_call;
mod php_exact_name_filter;
mod python_bound_below;
mod python_exact_name_filter;
mod python_file_bound_below;
mod python_from_imports;
mod python_memo;
mod python_memo_clear;
mod python_memo_from_imports;
mod python_statement_starts;
mod ref_line;
pub(crate) use exact_name_filter::exact_name_filter;
pub(crate) use fits_bare_python_call::fits_bare_python_call;
pub(crate) use has_no_receiver_on_line::has_no_receiver_on_line;
pub(crate) use is_bare_python_call::is_bare_python_call;
pub(crate) use is_cfml_method_in_scope::is_cfml_method_in_scope;
pub(crate) use is_cross_file_reachable::is_cross_file_reachable;
pub(crate) use is_define_constant::is_define_constant;
pub(crate) use is_js_locally_bound::is_js_locally_bound;
pub(crate) use is_objc_declared_type_ref::is_objc_declared_type_ref;
pub(crate) use is_python_import_alias::is_python_import_alias;
pub(crate) use is_python_locally_bound::is_python_locally_bound;
pub(crate) use is_python_name_imported_from_outside::is_python_name_imported_from_outside;
pub(crate) use is_python_project_module::is_python_project_module;
pub(crate) use is_receiver_less_at::is_receiver_less_at;
pub(crate) use is_receiver_less_call::is_receiver_less_call;
pub(crate) use is_sealed_module::is_sealed_module;
pub(crate) use objc_declared_type_pool::objc_declared_type_pool;
pub(crate) use python_bound_below::python_bound_below;
pub(crate) use python_exact_name_filter::python_exact_name_filter;
pub(crate) use python_file_bound_below::python_file_bound_below;
pub(crate) use python_from_imports::python_from_imports;
pub(crate) use python_memo::PythonMemo;
pub(crate) use python_memo_from_imports::python_memo_from_imports;
pub(crate) use python_statement_starts::python_statement_starts;
#[cfg(test)]
mod is_objc_declared_type_ref_tests;
#[cfg(test)]
mod objc_declared_type_pool_tests;
#[cfg(test)]
mod objc_declared_type_refs_tests;
#[cfg(test)]
mod exact_name_filter_tests;
#[cfg(test)]
mod cfml_chain_tests;
#[cfg(test)]
mod has_no_receiver_on_line_tests;
#[cfg(test)]
mod cfml_component_files_tests;
#[cfg(test)]
mod cfml_exact_name_filter_tests;
#[cfg(test)]
mod dotnet_type_position_filter_tests;
#[cfg(test)]
mod is_cfml_method_in_scope_tests;
#[cfg(test)]
mod is_bare_php_call_tests;
#[cfg(test)]
mod is_bare_r_call_tests;
#[cfg(test)]
mod is_define_constant_tests;
#[cfg(test)]
mod is_js_locally_bound_tests;
#[cfg(test)]
mod is_js_regex_word_at_tests;
#[cfg(test)]
mod js_balanced_group_tests;
#[cfg(test)]
mod js_declares_tests;
#[cfg(test)]
mod js_has_parameter_tests;
#[cfg(test)]
mod js_keyword_sites_tests;
#[cfg(test)]
mod js_name_at_tests;
#[cfg(test)]
mod js_parameter_binds_tests;
#[cfg(test)]
mod js_parameter_parts_tests;
#[cfg(test)]
mod is_receiver_less_at_tests;
#[cfg(test)]
mod is_receiver_less_call_tests;
#[cfg(test)]
mod is_cross_file_reachable_tests;
#[cfg(test)]
mod is_sealed_module_tests;
#[cfg(test)]
mod is_unexported_module_binding_tests;
#[cfg(test)]
mod esm_export_list_tests;
#[cfg(test)]
mod has_cjs_export_tests;
#[cfg(test)]
mod has_esm_export_tests;
#[cfg(test)]
mod has_import_statement_tests;
#[cfg(test)]
mod has_match_tests;
#[cfg(test)]
mod is_esm_family_tests;
#[cfg(test)]
mod opens_call_tests;
#[cfg(test)]
mod php_exact_name_filter_tests;
#[cfg(test)]
mod ref_line_tests;
#[cfg(test)]
mod fits_bare_python_call_tests;
#[cfg(test)]
mod is_bare_python_call_tests;
#[cfg(test)]
mod is_python_import_alias_tests;
#[cfg(test)]
mod is_python_locally_bound_tests;
#[cfg(test)]
mod is_python_name_imported_from_outside_tests;
#[cfg(test)]
mod python_bound_below_tests;
#[cfg(test)]
mod python_from_imports_tests;
#[cfg(test)]
mod python_statement_starts_tests;
#[cfg(test)]
mod is_python_project_module_tests;
#[cfg(test)]
mod python_exact_name_filter_tests;
#[cfg(test)]
mod python_file_bound_below_tests;
#[cfg(test)]
mod python_memo_clear_tests;
#[cfg(test)]
mod python_memo_from_imports_tests;
