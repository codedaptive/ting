//! `rust_trait_impl_header`: the `impl Trait for Type` a Rust method is declared in.

use crate::parse_rust_impl_header::parse_rust_impl_header;
use crate::rust_impl_header::RustImplHeader;
use resolve_rust_members::rust_impl_header_line;
use resolve_rust_context::rust_lines_of;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// How many lines after an `impl` line its header may run before its `{`.
const HEADER_LINES: usize = 8;

/// Text with its `//` comment cut.
fn uncommented(line: &str) -> &str {
    line.split("//").next().unwrap_or(line)
}

/// The `impl Trait<…> for Type<…>` header `method` is declared in (the fork's `rustTraitImplHeader`): read from the
/// nearest `impl` line above it and the lines after it up to its `{`. `None` for an inherent impl, or none.
pub fn rust_trait_impl_header(method: &Node, cx: RustCx) -> Option<RustImplHeader> {
    let lines = rust_lines_of(&method.file_path, cx)?;
    let i = rust_impl_header_line(&lines, method.start_line)?;
    let mut text = uncommented(&lines[i]).to_string();
    let mut j = i + 1;
    while !text.contains('{') && j < lines.len().min(i + HEADER_LINES) {
        text.push(' ');
        text.push_str(uncommented(&lines[j]));
        j += 1;
    }
    parse_rust_impl_header(&text)
}
