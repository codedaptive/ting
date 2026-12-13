//! `sha256_prefix`: the short digest every module-config entry carries.

use sha2::{Digest, Sha256};

/// The first 16 lowercase hex digits of the SHA-256 of `text`'s bytes, the form of the fork's
/// `createHash('sha256').update(read).digest('hex').slice(0, 16)` (fork 4fdda779 src/resolution/index.ts:320).
pub(super) fn sha256_prefix(text: &str) -> String {
    Sha256::digest(text.as_bytes())
        .iter()
        .take(8)
        .map(|b| format!("{b:02x}"))
        .collect()
}
