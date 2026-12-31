//! Name matching (fork `name-matcher.ts`, the language-neutral core): file path (`match_by_file_path`, a path-like
//! reference to the file node it names), qualified name, `Receiver.method`, exact name,
//! and the scoring that picks among several same-named candidates; for Swift the shared instance-method machinery:
//! a method on a known type (`method_on_type`), chained calls (`call_chain`), receiver types (`receiver_type`, which
//! Rust, Python, the JS family, Objective-C, CFML, Dart, Lua, Luau, PHP, C# and Ruby also read), member calls through their receiver
//! (`method_call`, which they also take in part) and lexical reach (`visibility`); whether another file can name a
//! declaration at all (`visibility`, which the driver asks of the name match it settles on, though not on the
//! TypeScript/JavaScript/Python chain-call path); the Lua and Luau receiver step, library-call rule and bare-call
//! step with its memo (`lua`); PHP's type model, receiver step and `$this`/`self` call scope (`php`); C#'s receiver
//! step (`csharp_receiver`); the
//! per-language exact-name candidate filters (`exact_name_filters`, with the `java_scope`, `scala_scope`, `ruby_scope`, `dart_scope` (which also holds the Dart member-read and chain-link checks and
//! local-scope gate the driver applies) and `csharp_scope` folders it draws on, and the files they read
//! kept per resolver in `ExactNameMemo`); the member of the caller's own class, or what it inherits or is nested in,
//! that an exact-name call means (`enclosing_scope`); TypeScript and JavaScript calls on a field of the caller's class
//! (`ts_this_field`); JavaScript object literals that own their members, which `visibility` asks whether a bare name
//! reaches (`literal_holder`); and the fuzzy last resort (`fuzzy`).
//!
//! Past 150 lines only by the `#[cfg(test)]` declarations of its sibling test files (charter rule 5); the bridge
//! itself is under 90.

mod ambiguous_name_ceiling;
mod bare_call_receiver;
mod call_chain;
mod closest_copy;
mod compute_path_proximity;
mod csharp_receiver;
pub(crate) mod csharp_scope;
mod dart_scope;
mod dir_segments;
mod enclosing_scope;
mod ends_at_scope_boundary;
mod exact_name_confidence;
mod exact_name_filters;
mod exact_name_memo;
mod exact_name_memo_clear;
mod exact_name_memo_file;
mod exact_name_memo_package_objects;
mod file_text;
mod find_best_match;
mod fuzzy;
mod gate_language_match;
mod is_browser_host_global;
mod is_collapsed_self_recursion;
mod is_decisive_same_file_match;
mod is_import_shadowed_by_js_binding;
mod is_js_global_self;
mod java_scope;
mod jvm_receiver;
mod literal_holder;
mod lua;
mod match_arkui_attribute;
mod match_by_exact_name;
mod match_by_file_path;
pub mod match_by_qualified_name;
mod match_class_method;
mod go_receiver;
mod match_receiver;
pub mod match_reference;
mod retarget_self_overload;
mod method_call;
pub(crate) mod method_on_type;
mod other_supertype_named;
mod owner_path_of;
mod path_proximity_from_dirs;
mod php;
mod prefer_call_site_file;
mod receiver_type;
mod ruby_scope;
mod scala_scope;
mod shared_dir_depth;
mod ts_class_head;
mod ts_this_field;
mod uses_name_only_as_receiver;
mod visibility;
mod written_receiver;
pub(crate) use call_chain::match_scoped_call_chain;
pub(crate) use dart_scope::gate_dart_local;
pub(crate) use dart_scope::library as dart_library;
pub(crate) use dart_scope::is_dart_chain_link;
pub(crate) use dart_scope::match_dart_chain_link;
pub(crate) use dart_scope::match_dart_member_read;
pub use exact_name_memo::ExactNameMemo;
pub(crate) use csharp_scope::csharp_type_arity_fits;
pub(crate) use lua::match_lua_bare_call;
pub(crate) use lua::LuaMemo;
pub use gate_language_match::gate_language_match;
pub(crate) use is_import_shadowed_by_js_binding::is_import_shadowed_by_js_binding;
pub(crate) use literal_holder::resolve_object_literal_binding;
pub use match_by_exact_name::match_by_exact_name;
pub(crate) use match_by_file_path::match_by_file_path;
pub(crate) use method_on_type::{methods_of, resolve_method_on_type};
pub use match_by_qualified_name::match_by_qualified_name;
pub use match_class_method::match_class_method;
pub use match_reference::match_reference;
pub use method_call::is_std_method_name;
pub(crate) use method_call::declared_supertypes;
pub(crate) use method_call::go_member_function_ref;
pub(crate) use method_call::shares_receiver_word;
pub use prefer_call_site_file::prefer_call_site_file;
pub(crate) use receiver_type::infer_member_receiver_type;
pub(crate) use shared_dir_depth::shared_dir_depth;
pub(crate) use exact_name_filters::is_define_constant;
pub(crate) use exact_name_filters::is_objc_declared_type_ref;
pub(crate) use exact_name_filters::is_receiver_less_at;
pub(crate) use exact_name_filters::is_receiver_less_call;
use ts_class_head::ts_class_head;
pub(crate) use visibility::is_lexically_reachable;
pub(crate) use visibility::is_test_suite_path;
pub(crate) use visibility::is_visible_across_files;
pub(crate) use visibility::is_visible_across_files_with_rust;
#[cfg(test)]
mod is_collapsed_self_recursion_tests;
#[cfg(test)]
mod is_js_global_self_tests;
#[cfg(test)]
mod is_browser_host_global_tests;
#[cfg(test)]
mod uses_name_only_as_receiver_tests;
#[cfg(test)]
mod bare_call_receiver_tests;
#[cfg(test)]
mod closest_copy_tests;
#[cfg(test)]
mod compute_path_proximity_tests;
#[cfg(test)]
mod dir_segments_tests;
#[cfg(test)]
mod ends_at_scope_boundary_tests;
#[cfg(test)]
mod exact_name_confidence_tests;
#[cfg(test)]
mod exact_name_memo_clear_tests;
#[cfg(test)]
mod exact_name_memo_file_tests;
#[cfg(test)]
mod exact_name_memo_package_objects_tests;
#[cfg(test)]
mod exact_name_memo_tests;
#[cfg(test)]
mod find_best_match_tests;
#[cfg(test)]
mod gate_language_match_tests;
#[cfg(test)]
mod is_decisive_same_file_match_tests;
#[cfg(test)]
mod is_import_shadowed_by_js_binding_tests;
#[cfg(test)]
mod match_arkui_attribute_tests;
#[cfg(test)]
mod match_by_exact_name_bare_call_tests;
#[cfg(test)]
mod match_by_exact_name_enclosing_scope_tests;
#[cfg(test)]
mod match_by_exact_name_java_tests;
#[cfg(test)]
mod match_by_exact_name_ruby_tests;
#[cfg(test)]
mod match_by_exact_name_scala_dart_tests;
#[cfg(test)]
mod match_by_exact_name_tests;
#[cfg(test)]
mod match_by_file_path_tests;
#[cfg(test)]
mod match_by_qualified_name_tests;
#[cfg(test)]
mod match_class_method_tests;
#[cfg(test)]
mod match_receiver_tests;
#[cfg(test)]
mod match_reference_fuzzy_tests;
#[cfg(test)]
mod match_reference_inheritance_tests;
#[cfg(test)]
mod match_reference_jvm_tests;
#[cfg(test)]
mod match_reference_self_target_tests;
#[cfg(test)]
mod match_reference_ts_this_field_tests;
#[cfg(test)]
mod match_reference_tests;
#[cfg(test)]
mod other_supertype_named_tests;
#[cfg(test)]
mod owner_path_of_tests;
#[cfg(test)]
mod path_proximity_from_dirs_tests;
#[cfg(test)]
mod prefer_call_site_file_tests;
#[cfg(test)]
mod retarget_self_overload_tests;
#[cfg(test)]
mod shared_dir_depth_tests;
#[cfg(test)]
mod ts_class_head_tests;
