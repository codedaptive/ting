//! Rust's walker mappings and hooks, from languages/rust.ts at 4fdda779.

mod extract_rust_return_type;
mod rust_extractor;
mod rust_hooks;
mod rust_language;
mod rust_metadata;

pub use rust_extractor::RustExtractor;
