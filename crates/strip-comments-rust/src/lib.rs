//! Masks Rust literals and comments while keeping lifetimes visible.

mod blank_rust_code;
mod is_ident_char;
pub use blank_rust_code::blank_rust_code;
pub use is_ident_char::is_ident_char;
