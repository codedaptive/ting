//! Swift types for reference resolution.

mod bare_scope_depth;
mod declaration_for;
mod declared_supertypes;
mod declares_member;
mod extended_path;
mod inherited_type_names;
mod is_reducer_enum;
mod lines_of;
mod module_qualified;
mod nearest_overrides;
mod of_declaration;
mod owner_path;
mod seen_modules;
mod static_call_visible;
mod swift_supertype_chain;
mod swift_types;
mod type_nodes_at;
mod type_path;
mod written_name;

pub use swift_types::SwiftTypes;
