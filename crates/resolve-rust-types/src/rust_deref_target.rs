//! `rust_deref_target`: a custom pointer's Target, read in its impl's lexical scope.

use crate::rust_captures::rust_captures;
use crate::rust_written_type::RustWrittenType;
use resolve_rust_impls::parse_rust_impl_header;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_context::RustCx;

pub fn rust_deref_target(
    name: &str,
    files: &[String],
    cx: RustCx,
) -> Option<RustWrittenType> {
    for file in files {
        let Some(scopes) = rust_scopes_of(file, cx) else {
            continue;
        };
        for b in &scopes.impls {
            let Some(h) = parse_rust_impl_header(&scopes.code[b.at..b.from]) else {
                continue;
            };
            if h.trait_name != "Deref" || h.self_ty != name {
                continue;
            }
            if let Some(m) = rust_captures(
                r"\btype\s+Target\s*=\s*([^;]+);",
                scopes
                    .code
                    .get(b.from + 1..(b.from + 601).min(scopes.code.len()))
                    .unwrap_or_default(),
            ) {
                return Some(RustWrittenType {
                    text: m[1].trim().to_string(),
                    file: file.clone(),
                    at: b.from + 1,
                    ..Default::default()
                });
            }
        }
    }
    None
}
