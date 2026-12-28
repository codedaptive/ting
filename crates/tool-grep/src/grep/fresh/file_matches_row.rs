use ::shared::FileRecord;
use ::source_files::hash_content;
use ::source_files::oversize_stamp;
use ::source_files::MAX_SOURCE_FILE_SIZE_BYTES;
use std::path::Path;

pub fn file_matches_row(
    source: &dyn ::shared::FileSource,
    abs: &Path,
    row: &FileRecord,
) -> Result<bool, ::shared::FileSourceError> {
    let metadata = match source.metadata(abs) {
        Err(::shared::FileSourceError::NotAFile) => return Ok(false),
        result => result?,
    };
    if metadata.kind != ::shared::EntryKind::File {
        return Ok(false);
    }
    if metadata.size == row.size && metadata.modified_at == Some(row.modified_at) {
        return Ok(true);
    }
    if metadata.size > MAX_SOURCE_FILE_SIZE_BYTES {
        return Ok(hash_content(&oversize_stamp(metadata.size)) == row.content_hash);
    }
    let Some(bytes) = source.read_file(abs, MAX_SOURCE_FILE_SIZE_BYTES)?.bytes else {
        return Ok(false);
    };
    Ok(hash_content(&String::from_utf8_lossy(&bytes)) == row.content_hash)
}
