//! Pascal calls for reference resolution.

mod declaration_in_scope;
mod declared_forward;
mod gate_pascal_call;
mod head_of;
mod is_bare_call;
mod is_nested_routine;
mod is_pascal_built_in;
mod is_procedural_data;
mod match_pascal_nested_call;
mod match_pascal_system_call;
mod nested_routine_in_scope;
mod pascal_built_in_answer;
mod path_head;

pub use declaration_in_scope::declaration_in_scope;
pub use gate_pascal_call::gate_pascal_call;
pub use head_of::head_of;
pub use is_procedural_data::is_procedural_data;
pub use pascal_built_in_answer::pascal_built_in_answer;
pub use path_head::PathHead;

mod language;
pub use language::PascalResolver;
