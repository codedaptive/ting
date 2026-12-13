//! The Rust and Swift parses the orphan rules read (fork orphans.ts `parseRust` / `parseSwift`): test and entry
//! attributes, `#[cfg(test)]` module ranges, Swift type paths and protocol requirements, reduced to positions so the
//! tree is freed at once.

mod add_decl;
mod decl;
mod file_parse;
mod file_parse_decls_at;
mod line_span;
mod parse_rust;
mod parse_swift;
mod parse_tree;
mod point_row_col;
mod swift_protocol_requirements;
pub use decl::Decl;
pub use file_parse::FileParse;
pub use line_span::LineSpan;
pub use parse_rust::parse_rust;
pub use parse_swift::parse_swift;
