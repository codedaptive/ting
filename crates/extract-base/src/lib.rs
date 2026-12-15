//! Shared extraction helpers, kernel decoding and grammar-driven walkers.

pub use extract_base_commonjs as commonjs;
pub use extract_base_control::{ExtractCancel, KernelError};
pub use extract_base_cpp as cppmacro;
pub use extract_base_dart::dart;
pub use extract_base_decode as decode;
pub use extract_base_javascript::{javascript, typescript};
pub use extract_base_lua::{lua, luau};
pub use extract_base_markup as markup;
pub use extract_base_python::python;
pub use extract_base_records::*;
pub use extract_base_rust::rust;
pub use extract_base_swift::swift;
pub use extract_base_syntax::is_js_whitespace;

/// The walker, source positions and the interfaces implemented by language hooks.
pub mod tree_sitter {
    pub use extract_base_context::{
        ExtractorContext, ImportHookOutcome, ImportInfo, LanguageExtractor, LanguageHooks, MetadataHooks, NodeExtra,
        WalkerOptions,
    };
    pub use extract_base_members::C_CLASS_LIKE_SPECIFIERS;
    pub use extract_base_positions::{parse_source, OffsetMap, ParseEncoding, PositionLayer, WalkSource};
    pub use extract_base_receivers::{is_word_name, RUST_RECEIVER_CHAIN_MAX_LINKS};
    pub use extract_base_symbols::filtered_docstring;
    pub use extract_base_syntax::{named_children, strip_quotes, strip_vb_type_args};
    pub use extract_base_walker::{extract_tree_sitter, extract_tree_sitter_timed, extract_tree_sitter_with, read_a_tree};
}

pub mod c_family;
pub mod text;
pub mod cpp_methods;
pub mod components;
pub mod preprocess;
