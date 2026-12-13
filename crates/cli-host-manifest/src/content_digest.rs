//! `content_digest`: the content identity install records for a file it placed.

use std::io::{ErrorKind, Read};

const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const PRIME: u64 = 0x0100_0000_01b3;

/// The FNV-1a 64 hash of every byte `reader` yields, as `fnv1a64:` and 16 hex digits. It tells a file install
/// placed from one changed since, not a guard against a crafted collision, so a std-only hash is enough. The bytes
/// are read in chunks, so a binary is never held in memory whole; a read error is returned.
pub fn content_digest(reader: &mut dyn Read) -> std::io::Result<String> {
    let mut hash = OFFSET_BASIS;
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let read = match reader.read(&mut chunk) {
            Ok(0) => return Ok(format!("fnv1a64:{hash:016x}")),
            Ok(read) => read,
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        for &byte in &chunk[..read] {
            hash = (hash ^ u64::from(byte)).wrapping_mul(PRIME);
        }
    }
}
