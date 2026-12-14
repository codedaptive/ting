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

pub use control::{parser_error_result, ExtractCancel, KernelError};
pub use extract_base_records::{build_file_record, parsed_by_language, EXTRACTION_VERSION, KERNEL_LANGUAGES, TS_SIDE_LANGUAGES};
pub use shared_model::FILE_LEVEL_LANGUAGES;
pub use syntax::is_js_whitespace;

/// The walker, source positions and the interfaces implemented by language hooks.
pub mod tree_sitter {
    pub use extract_base_context::{
        ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks, MetadataHooks, NodeExtra,
        WalkerOptions,
    };
    pub use crate::calls::{function_call_name, normalize_call_name};
    pub use crate::inheritance::inheritance_links;
    pub use crate::references::{binding_names, function_ref_spec, normalize_fn_value};
    pub use crate::receivers::{receiver_call_name, strip_rust_turbofish};
    pub use crate::syntax::initializer_signature;
    pub use crate::members::C_CLASS_LIKE_SPECIFIERS;
    pub use extract_base_positions::{parse_source, OffsetMap, ParseEncoding, PositionLayer, WalkSource};
    pub use crate::receivers::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};
    pub use crate::symbols::filtered_docstring;
    pub use crate::syntax::{named_children, strip_quotes, strip_vb_type_args};
    pub use crate::walker::{extract_tree_sitter, extract_tree_sitter_timed, extract_tree_sitter_with, read_a_tree};
}
