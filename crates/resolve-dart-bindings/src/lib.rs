//! Dart bindings for reference resolution.

mod bind_locals;
mod bind_parameters;
mod destructurings;
mod for_head_names;
mod free_words;
mod is_call_arguments;
mod is_declaration_type;
mod is_ident_start;
mod match_brackets;
mod parameter_names;
mod pattern_binders;
mod pattern_variables;
mod read_scopes;
mod starts_free;

pub use read_scopes::read_scopes;
