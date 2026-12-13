//! A recorded file's record matching an empty file, for tests of answers built from a real index.
//! An answer lists a recorded file as `Stale:` when the file on disk fails rule 33's hash test against its record; a
//! recorded file written empty (`write_empty_files`) with this record of the empty text's hash matches it, so a
//! fixture built from these gives the same answer whether or not a recorded file missing from disk also counts as
//! stale.

use ::shared::{FileRecord, Language};
use ::tool_support::project::test_project::file_record;

/// The record of `path` with `symbols` symbols in `language`, matching an empty file.
pub fn empty_file_record(path: &str, language: Language, symbols: u32) -> FileRecord {
    FileRecord { content_hash: ::source_files::hash_content(""), size: 0, ..file_record(path, language, symbols) }
}
