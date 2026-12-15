//! Extract a source file, check its syntax or read facts from its parse tree.

pub use extract_check as parse_check;
pub use extract_check::{parse_check, ParseCheckAnswer, ParseError, UnsupportedReason};
pub use extract_base::kernel_parse::{extract_file, extract_file_within};
pub use extract_language::{extract_language_source, extract_language_source_with};
pub use extract_markup::extract_markup_file;

/// Rust and Python reads for Xiu.
pub mod xiu_reads {
    pub use extract_arg_side_effects::*;
    pub use extract_imports::*;
    pub use extract_inline_facts::*;
}

pub use xiu_reads::*;
