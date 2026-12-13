//! Pascal parenless for reference resolution.

mod assigned_routine_type;
mod is_pascal_parenless_ref;
mod match_parenless_ref;
mod member_at_path;
mod member_through_path;
mod parenless_mode;
mod parse_parenless;
mod path_member;

pub use is_pascal_parenless_ref::is_pascal_parenless_ref;
pub use match_parenless_ref::match_parenless_ref;
