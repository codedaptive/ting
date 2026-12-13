//! Comment and string masking for source-text scans.

pub use strip_comments_rust::{blank_rust_code, is_ident_char};

/// Language-specific scanners that preserve byte offsets.
pub mod strip_comments {
    pub use strip_comments_languages::*;
    pub use strip_comments_strings::*;
}
