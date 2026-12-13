//! Content identity for safe source reuse, never an mtime or index stamp.
use ::source_model::hash_content;
/// Uses the existing full SHA-256 helper rather than adding a SHA-1 dependency. This identity is internal;
/// UTF-16 length matches the fork's character accounting and the hash covers every original UTF-8 byte.
pub fn file_fingerprint(content: &str) -> String {
    format!("{}:{}", content.encode_utf16().count(), hash_content(content))
}
