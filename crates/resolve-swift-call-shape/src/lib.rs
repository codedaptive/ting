//! Swift call shape for reference resolution.

mod is_swift_call_target;
mod is_swift_member_kind;
mod is_swift_owner_kind;
mod is_swift_target_visible;
mod max_swift_types;
mod nearest_swift_members;
mod owner_of;
mod read_swift_call;
mod receiver_name;
mod swift_call;
mod swift_call_kind;
mod swift_call_site;
mod swift_decl_of;
mod swift_declares_label;
mod swift_head_of;
mod swift_hierarchy_at;
mod swift_std_supers;
mod swift_type_closure;

pub use read_swift_call::read_swift_call;
pub use swift_call::SwiftCall;
pub use swift_call_kind::SwiftCallKind;
pub use swift_call_site::SwiftCallSite;
pub use swift_decl_of::swift_decl_of;
