//! Attach Rust macro calls to the innermost owner in a decoded file.

mod append_rust_macro_calls;
pub use append_rust_macro_calls::append_rust_macro_calls;

mod calls;
