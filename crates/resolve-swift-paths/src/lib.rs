//! Swift paths for reference resolution.

mod blank_string_literals;
mod chain;
mod declared_in;
mod declares_extension;
mod generic_args;
mod head_text;
mod is_exported_import;
mod is_swift_type_path_call;
mod is_type_kind;
mod module_identity_of;
mod parent_path;
mod pick_declaration;
mod re_exports;
mod scored;
mod swift_memo;
mod swift_memo_clear;
mod written_path;

pub use blank_string_literals::blank_string_literals;
pub use chain::Chain;
pub use declared_in::declared_in;
pub use declares_extension::declares_extension;
pub use generic_args::strip_generic_args;
pub use head_text::head_text;
pub use is_exported_import::is_exported_import;
pub use is_swift_type_path_call::is_swift_type_path_call;
pub use is_type_kind::is_type_kind;
pub use module_identity_of::module_identity_of;
pub use parent_path::parent_path;
pub use pick_declaration::pick_declaration;
pub use re_exports::ReExports;
pub use scored::Scored;
pub use swift_memo::SwiftMemo;
pub use written_path::written_path;
