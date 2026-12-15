//! Grammar-driven extraction, source positions and shared language rules.
#[macro_use]
extern crate kernel;

mod body;
mod calls;
mod context;
mod control;
mod declarations;
mod imports;
mod inheritance;
mod members;
mod objects;
mod pascal;
pub use parse_within_budget::parse_within_budget;
mod parse_within_budget;
pub use parse_timeout_ms::parse_timeout_ms;
mod parse_timeout_ms;
use extract_base_positions as positions;
mod receivers;
mod references;
mod symbols;
mod syntax;
mod types;
mod variables;
mod walker;

pub mod commonjs;
pub mod cppmacro;
pub mod dart;
pub mod decode;
pub mod javascript;
pub mod lua;
pub mod luau;
pub mod markup;
pub mod python;
pub mod rust;
pub mod swift;
pub mod typescript;

pub use control::{kernel_message_error, parser_error_result, KernelError};
pub use extract_base_records::{parsed_by_language, EXTRACTION_VERSION};
pub use syntax::is_js_whitespace;

/// The grammar walker and the syntax helpers used by language hooks.
pub mod tree_sitter {
    pub use extract_base_context::{LanguageExtractor, LanguageHooks};
    pub use crate::calls::{function_call_name, normalize_call_name};
    pub use crate::inheritance::inheritance_links;
    pub use crate::references::{binding_names, function_ref_spec, normalize_fn_value};
    pub use crate::receivers::{receiver_call_name, strip_rust_turbofish};
    pub use crate::syntax::initializer_signature;
    pub use crate::members::C_CLASS_LIKE_SPECIFIERS;
    pub use crate::receivers::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};
    pub use crate::symbols::filtered_docstring;
    pub use crate::syntax::{named_child_of_kind, named_children, strip_quotes, strip_vb_type_args};
    pub use crate::walker::{extract_tree_sitter, extract_tree_sitter_timed, extract_tree_sitter_with, read_a_tree};
}

pub mod c_family;
pub mod text;
pub mod cpp_methods;
pub mod components;
pub mod preprocess;
pub mod sfc;
pub mod kernel_parse;
