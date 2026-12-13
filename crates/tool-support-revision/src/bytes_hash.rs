//! `bytes_hash`: the hash Xiu's answers give a file, from bytes already read.

use ::sha2::{Digest, Sha256};

/// The lowercase hex SHA-256 of `bytes`, a file's raw disk bytes: the spec's `hash` (server spec rule 33). It hashes
/// the raw bytes, unlike the stored `content_hash`, which hashes the indexed text (lossy UTF-8, or the oversize
/// stamp). An answer that hashes the same read it takes offsets and source from never pairs one version of the file
/// with another's hash.
pub fn bytes_hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}
