//! `is_rust_generic_param`: is a name a generic type parameter of the function or impl around a reference?

use crate::rust_impl_line_at::rust_impl_line_at;
use resolve_rust_context::rust_lines_of;
use resolve_rust_context::RustCx;
use resolve_base_cache::cached_regex::cached_regex;
use resolve_base_model::types::UnresolvedRef;

/// Whether `name` (an upper-case word) is a generic type parameter declared between the `impl` / `trait` header around
/// `r` (or the file's start) and its line (the fork's `isRustGenericParam`): `fn f<V: Visitor>`, `impl<'de, E>`, read as
/// a `<…>` list, one level of nesting deep, that names it followed by `:`, `,`, `>` or `=`. A type an argument list
/// names (`Pin<File>`) reads as one too, as in the fork.
pub fn is_rust_generic_param(name: &str, r: &UnresolvedRef, cx: RustCx) -> bool {
    let upper = name.bytes().next().is_some_and(|c| c.is_ascii_uppercase())
        && name.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
    if !upper {
        return false;
    }
    let Some(lines) = rust_lines_of(&r.file_path, cx) else {
        return false;
    };
    let from = (rust_impl_line_at(&r.file_path, r.line, cx) as usize).saturating_sub(1);
    let to = (r.line as usize).min(lines.len());
    if from >= to {
        return false;
    }
    let text = lines[from..to].join("\n");
    let pattern = format!(
        r"<[^<>]*(?:<[^<>]*>[^<>]*)*\b{}\b\s*[:,>=]",
        regex::escape(name)
    );
    cached_regex(&pattern).is_some_and(|re| re.is_match(&text))
}
