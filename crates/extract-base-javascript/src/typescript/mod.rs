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
pub(crate) use classify_ts_class_member::classify_ts_class_member;
pub(crate) use extract_tsjs_import::extract_tsjs_import;
pub(crate) use has_export_ancestor::has_export_ancestor;
pub(crate) use modifiers::has_async_child;
pub(crate) use modifiers::has_static_modifier;
pub(crate) use modifiers::is_const_declaration;
pub(crate) use resolve_field_body::resolve_field_body;
pub use typescript_extractor::TypeScriptExtractor;

mod modifiers;
