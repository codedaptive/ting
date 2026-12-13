//! Swift calls for reference resolution.

mod gate_swift_type_target;
mod is_swift_type_call;
mod is_swift_type_member_call;
mod resolve_swift_qualified_supertype;
mod resolve_swift_type_call;
mod resolve_swift_type_path_call;
mod swift_extended_conformances;
mod swift_type_qualified_call_edges;
mod swift_unresolved_type_member_edges;

pub use gate_swift_type_target::gate_swift_type_target;
pub use is_swift_type_call::is_swift_type_call;
pub use resolve_swift_qualified_supertype::resolve_swift_qualified_supertype;
pub use resolve_swift_type_call::resolve_swift_type_call;
pub use resolve_swift_type_path_call::resolve_swift_type_path_call;
pub use swift_extended_conformances::swift_extended_conformances;
pub use swift_type_qualified_call_edges::swift_type_qualified_call_edges;
pub use swift_unresolved_type_member_edges::swift_unresolved_type_member_edges;
