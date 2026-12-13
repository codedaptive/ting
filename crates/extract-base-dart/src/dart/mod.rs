//! Dart's walker mappings, hooks and metadata, from languages/dart.ts at 4fdda779.

mod dart_bare_call;
mod dart_callee;
mod dart_callee_of_arg_part;
mod dart_hooks;
mod dart_in_misparsed_generic_call;
mod dart_language;
mod dart_member_read;
mod dart_metadata;
mod dart_signature;
mod dart_uri_text;
mod extract_dart_constant;
mod extract_dart_import;
mod link_dart_declared_types;

mod constructors;
mod members;
mod navigation;

/// Dart's tree-sitter walker: its grammar mappings, hooks and metadata are in dart_language.rs, dart_hooks.rs and
/// dart_metadata.rs.
#[derive(Default)]
pub struct DartExtractor;
