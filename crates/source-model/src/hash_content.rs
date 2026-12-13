//! `hash_content`: the content hash the index stores for a file.

use sha2::{Digest, Sha256};

/// The lowercase hex SHA-256 of `content`'s UTF-8 bytes: the fork's `hashContent`
/// (`crypto.createHash('sha256').update(content).digest('hex')`), so either tool's hash matches the other's. The text
/// hashed is what `indexed_text` gives: the file's text, or its oversize stamp.
pub fn hash_content(content: &str) -> String {
    Sha256::digest(content.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
