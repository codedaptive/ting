//! TypeScript's and TSX's walker mappings and hooks, from languages/typescript.ts at 4fdda779, and the class
//! member, import and modifier helpers the JavaScript walker shares with them.
mod callable_field_value;
mod classify_ts_class_member;
mod extract_tsjs_import;
mod has_export_ancestor;
mod is_ambient_export;
mod is_ambient_function_signature;
mod resolve_field_body;
mod typescript_extractor;
mod typescript_hooks;
mod typescript_language;
mod typescript_metadata;
pub use classify_ts_class_member::classify_ts_class_member;
pub use extract_tsjs_import::extract_tsjs_import;
pub(crate) use has_export_ancestor::has_export_ancestor;
pub use modifiers::has_async_child;
pub use modifiers::has_static_modifier;
pub use modifiers::is_const_declaration;
pub use resolve_field_body::resolve_field_body;
pub use typescript_extractor::TypeScriptExtractor;

mod modifiers;
pub mod kinds;
pub use is_ambient_function_signature::is_ambient_function_signature;
pub use typescript_metadata::{explicit_or_ambient_export, signature, visibility};
