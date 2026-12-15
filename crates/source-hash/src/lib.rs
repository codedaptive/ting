//! Select the text that indexing reads and compute its content hash.
mod has_mpeg_ts_extension;
mod indexed_hash_input;
mod indexed_text;
mod is_mpeg_transport_stream;
mod oversize_stamp;

pub use has_mpeg_ts_extension::has_mpeg_ts_extension;
pub use indexed_hash_input::{indexed_hash, indexed_hash_input};
pub use indexed_text::indexed_text;
pub use is_mpeg_transport_stream::{is_mpeg_transport_stream, MPEG_TS_SNIFF_BYTES};
pub use oversize_stamp::oversize_stamp;

use sha2::{Digest, Sha256};

/// The lowercase hex SHA-256 of `content`'s UTF-8 bytes: the fork's `hashContent`
/// (`crypto.createHash('sha256').update(content).digest('hex')`), so either tool's hash matches the other's. The text
/// hashed is what `indexed_text` gives: the file's text, or its oversize stamp.
pub fn hash_content(content: &str) -> String {
    Sha256::digest(content.as_bytes()).iter().map(|byte| format!("{byte:02x}")).collect()
}
