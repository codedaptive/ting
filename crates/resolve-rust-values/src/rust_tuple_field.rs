//! `rust_tuple_field`: fields of a written tuple through references.

use resolve_rust_tokens::split_rust_top_level;
use resolve_base_cache::owned_captures;
use resolve_rust_types::RustWrittenType;

pub(crate) fn rust_tuple_field(written: &RustWrittenType, index: usize) -> Option<RustWrittenType> {
    let prefix = owned_captures(r"^(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)+", written.text.trim())
        .map_or(0, |m| m[0].len());
    let text = written
        .text
        .trim()
        .get(prefix..)?
        .strip_prefix('(')?
        .strip_suffix(')')?;
    Some(RustWrittenType {
        text: split_rust_top_level(text, b',').get(index)?.to_string(),
        wrappers: vec![],
        ..written.clone()
    })
}
