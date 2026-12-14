//! `indexed_hash_input`: the text whose hash the index stores for a file of a given size.

use super::oversize_stamp;
use source_data::MAX_SOURCE_FILE_SIZE_BYTES;

/// The fork's `indexedHashInput`: the file's content within the limit, the oversize stamp over it. Anything that
/// checks a file on disk against its stored hash must hash this, or every unchanged oversize file reads as changed.
/// `content` is only called within the limit.
pub fn indexed_hash_input(size: u64, content: impl FnOnce() -> String) -> String {
    if size > MAX_SOURCE_FILE_SIZE_BYTES {
        oversize_stamp(size)
    } else {
        content()
    }
}

/// Hash the indexed text of a bounded read, retaining the size stamp above the limit.
pub fn indexed_hash(source: &source_data::BoundedSource) -> String {
    let text = indexed_hash_input(source.stat.size, || {
        String::from_utf8_lossy(source.bytes.as_deref().unwrap_or_default()).into_owned()
    });
    crate::hash_content(&text)
}
