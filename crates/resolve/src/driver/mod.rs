//! The resolution driver (fork `src/resolution/index.ts`, the core): resolves references in the
//! fork's order and creates the edges.

mod cfml_component_path;
mod cfml_components_named;
mod clear_caches;
mod create_edges;
mod edge_metadata;
mod existence_name;
mod framework_candidates;
mod frameworks_for;
mod gate_answer;
mod gate_dart_self_reference;
mod gate_define_target;
mod gate_framework_language;
mod gate_go_target_kind;
mod gate_imports_target;
mod gate_rust_scope;
pub mod go;
mod has_any_possible_match;
mod has_any_possible_match_ignoring_case;
mod higher_confidence;
mod initialize;
mod is_chain_call;
mod is_go_stdlib_dropped_call;
mod is_js_built_in_or_external;
mod is_prerequisite;
mod is_unresolved_js_member_call;
mod match_cfml_component;
mod match_cfml_constructed_call;
mod match_cfml_include;
mod match_lua_require;
mod match_name;
mod match_rust_scoped_fallback;
mod owner_type_call_edges;
mod pascal;
mod promote_edge_kind;
mod razor;
mod reference_resolver;
mod reference_resolver_new;
mod reference_resolver_rust_memo;
mod reference_resolver_with_imports;
mod resolve_all;
mod resolve_all_with_progress;
mod resolve_framework_or_ordinary;
mod resolve_function_ref;
mod resolve_function_value;
mod resolve_member_chain;
mod resolve_one;
mod resolve_one_inner;
mod resolve_python_runtime_global;
mod run_scope;
mod swift_implicit_self_methods;
mod type_qualified_call_edges;
mod unresolved_type_member_edges;
mod via_import;
mod via_rust_path;
mod visible_name_match;
mod with_frameworks;
pub(crate) use is_prerequisite::is_prerequisite;
pub(crate) use owner_type_call_edges::owner_type_call_edges;
pub use reference_resolver::ReferenceResolver;
#[cfg(test)]
pub(crate) use run_scope::{next_run_id, RunScope};
pub(crate) use run_scope::{remembered_in_run, RunLruMemo};
#[cfg(test)]
mod cfml_component_path_tests;
#[cfg(test)]
mod cfml_components_named_tests;
#[cfg(test)]
mod config_per_run_tests;
#[cfg(test)]
mod clear_caches_tests;
#[cfg(test)]
mod create_edges_file_path_tests;
#[cfg(test)]
mod create_edges_tests;
#[cfg(test)]
mod existence_name_tests;
#[cfg(test)]
mod framework_candidates_tests;
#[cfg(test)]
mod frameworks_for_tests;
#[cfg(test)]
mod gate_dart_self_reference_tests;
#[cfg(test)]
mod gate_define_target_tests;
#[cfg(test)]
mod gate_framework_language_tests;
#[cfg(test)]
mod gate_go_target_kind_tests;
#[cfg(test)]
mod gate_imports_target_tests;
#[cfg(test)]
mod gate_rust_scope_tests;
#[cfg(test)]
mod has_any_possible_match_tests;
#[cfg(test)]
mod has_any_possible_match_ignoring_case_tests;
#[cfg(test)]
mod higher_confidence_tests;
#[cfg(test)]
mod initialize_tests;
#[cfg(test)]
mod is_go_stdlib_dropped_call_tests;
#[cfg(test)]
mod is_js_built_in_or_external_tests;
#[cfg(test)]
mod is_prerequisite_tests;
#[cfg(test)]
mod is_unresolved_js_member_call_tests;
#[cfg(test)]
mod match_cfml_component_tests;
#[cfg(test)]
mod match_cfml_constructed_call_tests;
#[cfg(test)]
mod match_cfml_include_tests;
#[cfg(test)]
mod match_lua_require_tests;
#[cfg(test)]
mod match_name_tests;
#[cfg(test)]
mod match_rust_scoped_fallback_tests;
#[cfg(test)]
mod owner_type_call_edges_tests;
#[cfg(test)]
mod reference_resolver_rust_memo_tests;
#[cfg(test)]
mod resolve_all_tests;
#[cfg(test)]
mod resolve_all_with_progress_tests;
#[cfg(test)]
mod resolve_all_with_progress_stop_tests;
#[cfg(test)]
mod resolve_framework_or_ordinary_tests;
#[cfg(test)]
mod resolve_function_ref_tests;
#[cfg(test)]
mod resolve_function_value_tests;
#[cfg(test)]
mod resolve_member_chain_tests;
#[cfg(test)]
mod resolve_one_arkui_tests;
#[cfg(test)]
mod resolve_one_dart_receiver_tests;
#[cfg(test)]
mod resolve_one_dart_tests;
#[cfg(test)]
mod resolve_one_define_gate_tests;
#[cfg(test)]
mod resolve_one_erlang_tests;
#[cfg(test)]
mod resolve_one_imports_target_tests;
#[cfg(test)]
mod resolve_one_inner_tests;
#[cfg(test)]
mod resolve_one_file_path_tests;
#[cfg(test)]
mod resolve_one_js_built_in_tests;
#[cfg(test)]
mod resolve_one_lua_tests;
#[cfg(test)]
mod resolve_one_go_gate_tests;
#[cfg(test)]
mod resolve_one_pascal_tests;
#[cfg(test)]
mod resolve_one_pascal_receiver_tests;
#[cfg(test)]
mod resolve_one_pascal_create_tests;
#[cfg(test)]
mod resolve_one_qualified_supertype_tests;
#[cfg(test)]
mod resolve_one_scoped_fallback_tests;
#[cfg(test)]
mod resolve_one_tests;
#[cfg(test)]
mod resolve_one_type_parameter_tests;
#[cfg(test)]
mod resolve_python_runtime_global_tests;
#[cfg(test)]
mod swift_implicit_self_methods_tests;
#[cfg(test)]
mod type_qualified_call_edges_tests;
#[cfg(test)]
mod unresolved_type_member_edges_tests;
#[cfg(test)]
mod via_import_tests;
#[cfg(test)]
mod via_rust_path_tests;
#[cfg(test)]
mod visible_name_match_tests;
#[cfg(test)]
mod with_frameworks_tests;
