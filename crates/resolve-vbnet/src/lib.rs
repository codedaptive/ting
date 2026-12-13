//! Vbnet for reference resolution.

mod is_vb_member_read;
mod is_vb_path_call;
mod match_vb_member_read;
mod match_vb_path_call;
mod match_vb_typed_call;
mod read_through;
mod vb_call_on_value;
mod vb_extension_for;
mod vb_member_path;

pub use match_vb_path_call::match_vb_path_call;
pub use match_vb_typed_call::match_vb_typed_call;
pub use is_vb_member_read::is_vb_member_read;
pub use is_vb_path_call::is_vb_path_call;
pub use match_vb_member_read::match_vb_member_read;

mod language;
pub use language::VbResolver;
