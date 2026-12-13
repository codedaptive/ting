//! Literal holder for reference resolution.

mod destructures_member;
mod file_blocks;
mod has_parameter_binding;
mod holder_path;
mod holder_scope_at;
mod host_global_prefixes;
mod is_object_literal_owner;
mod is_object_member_reachable_by_name;
mod is_path_holder;
mod js_block_index;
mod match_object_path_member;
mod object_literal_owner_of;
mod resolve_object_literal_binding;
mod this_object_of;

pub use host_global_prefixes::HOST_GLOBAL_PREFIXES;
pub use is_object_literal_owner::is_object_literal_owner;
pub use is_object_member_reachable_by_name::is_object_member_reachable_by_name;
pub use is_path_holder::is_path_holder;
pub use match_object_path_member::match_object_path_member;
pub use resolve_object_literal_binding::resolve_object_literal_binding;
