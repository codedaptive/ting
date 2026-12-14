//! Driver for reference resolution.

mod clear_caches;
mod create_edges;
mod frameworks_for;
mod gate_answer;
mod gate_go_target_kind;
mod gate_imports_target;
mod gate_rust_scope;
mod match_name;
mod reference_resolver;
mod reference_resolver_new;
mod resolve_all;
mod resolve_framework_or_ordinary;
mod resolve_function_value;
mod resolve_member_chain;
mod resolve_one;
mod resolve_one_inner;
mod via_import;
mod via_rust_path;
mod visible_name_match;

pub use reference_resolver::ReferenceResolver;
mod language_search;
pub use language_search::match_reference;
mod registry;
