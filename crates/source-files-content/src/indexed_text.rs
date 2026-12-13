//! `indexed_text`: the text the index parses and hashes for a file read with `read_bounded_source`.

use source_files_language::has_mpeg_ts_extension;
use source_files_language::is_mpeg_transport_stream;
use source_files_limits::oversize_stamp;
use source_files_limits::BoundedSource;
use source_files_language::MPEG_TS_SNIFF_BYTES;

/// The fork's `readSourceOrStamp`: the oversize stamp when the file is over the limit (its bytes were never read);
/// `None` when a `.ts` file's head is an MPEG transport stream, which is video, not TypeScript; otherwise the bytes
/// decoded as UTF-8 with invalid sequences replaced by U+FFFD, as Node's `buffer.toString('utf8')` does, so the
/// hash of this text matches the fork's. `file_path` is only looked at for its `.ts` extension.
pub fn indexed_text(file_path: &str, source: &BoundedSource) -> Option<String> {
    let Some(bytes) = &source.bytes else {
        return Some(oversize_stamp(source.stat.size));
    };
    if has_mpeg_ts_extension(file_path) && is_mpeg_transport_stream(&bytes[..bytes.len().min(MPEG_TS_SNIFF_BYTES)]) {
        return None;
    }
    Some(String::from_utf8_lossy(bytes).into_owned())
}
