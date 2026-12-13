//! `is_rust_trait_impl_method`: does a Rust method sit in an `impl Trait for Type` block?

use resolve_rust_members::rust_impl_header_line;
use crate::rust_lines_of::rust_lines_of;
use crate::rust_cx::RustCx;
use shared_model::Node;
use shared_model::NodeKind;

/// Whether the Rust method `candidate` sits in an `impl Trait for Type` block (the fork's `isRustTraitImplMethod`):
/// such a method carries no `pub` (the trait decides its visibility), so the extractor records it as private; it is
/// reachable wherever the trait is. Read from the nearest `impl` line above it, which must write ` for `.
pub fn is_rust_trait_impl_method(candidate: &Node, cx: RustCx) -> bool {
    if candidate.kind != NodeKind::Method {
        return false;
    }
    let Some(lines) = rust_lines_of(&candidate.file_path, cx) else {
        return false;
    };
    rust_impl_header_line(&lines, candidate.start_line).is_some_and(|i| {
        let line = lines[i].split("//").next().unwrap_or_default();
        let b = line.as_bytes();
        (1..b.len()).any(|k| {
            b[k - 1].is_ascii_whitespace()
                && line[k..].starts_with("for")
                && line[k + 3..].starts_with(char::is_whitespace)
        })
    })
}
