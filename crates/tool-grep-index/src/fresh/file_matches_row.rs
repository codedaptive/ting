use shared_model::FileRecord;
use source_api::SourceRead;
use source_hash::hash_content;
use source_hash::oversize_stamp;
use std::io;
use std::path::Path;

/// Compare size and modification time first, then hash bounded text or the oversize stamp.
/// Directories never match. A missing or unreadable file returns its source error.
pub fn file_matches_row(source: &dyn SourceRead, abs: &Path, row: &FileRecord) -> io::Result<bool> {
    let stat = match source.stat(abs) {
        Ok(stat) => stat,
        Err(error) if error.kind() == io::ErrorKind::InvalidInput => return Ok(false),
        Err(error) => return Err(error),
    };
    if stat.size == row.size && stat.modified_at == row.modified_at {
        return Ok(true);
    }
    if stat.size > source_data::MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(hash_content(&oversize_stamp(stat.size)) == row.content_hash);
    }
    let read = source.read_bounded_source(abs)?;
    let hash = match read.bytes {
        Some(bytes) => hash_content(&String::from_utf8_lossy(&bytes)),
        None => return Ok(false), // The file crossed the limit during the read.
    };
    Ok(hash == row.content_hash)
}
