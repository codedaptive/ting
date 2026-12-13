//! Matching for reference resolution.

mod constructs_via_bare_call;
mod decide_dart_reference;
mod lookup_callee_return_type;
mod match_arkui_attribute;
mod match_dotted_call_chain;
mod match_go_dotted_call_chain;
mod match_reference;
mod match_scoped_call_chain;
mod other_supertype_named;
mod retarget_self_overload;
mod split_chain_call;

pub use match_scoped_call_chain::match_scoped_call_chain;
pub use resolve_visibility::gate_language_match;
pub use match_reference::match_reference;
