//! Gates for reference resolution.

mod create_edges;
mod edge_metadata;
mod existence_name;
mod gate_dart_self_reference;
mod gate_define_target;
mod gate_framework_language;
mod has_any_possible_match;
mod has_any_possible_match_ignoring_case;
mod higher_confidence;
mod is_chain_call;
mod is_go_stdlib_dropped_call;
mod is_js_built_in_or_external;
mod is_prerequisite;
mod is_unresolved_js_member_call;
mod promote_edge_kind;
mod razor_usings;
mod resolve_razor_using;

pub use create_edges::create_edges;
pub use existence_name::existence_name;
pub use gate_dart_self_reference::gate_dart_self_reference;
pub use gate_define_target::gate_define_target;
pub use gate_framework_language::gate_framework_language;
pub use has_any_possible_match::has_any_possible_match;
pub use has_any_possible_match_ignoring_case::has_any_possible_match_ignoring_case;
pub use higher_confidence::higher_confidence;
pub use is_chain_call::is_chain_call;
pub use is_go_stdlib_dropped_call::is_go_stdlib_dropped_call;
pub use is_js_built_in_or_external::is_js_built_in_or_external;
pub use is_prerequisite::is_prerequisite;
pub use is_unresolved_js_member_call::is_unresolved_js_member_call;
pub use resolve_razor_using::resolve_razor_using;
