//! `is_stale`: whether a file on disk is behind its index record.

use ::shared::FileRecord;
use ::source_model::{hash_content, indexed_hash_input};
use source_api::SourceRead;
use std::io::ErrorKind;
use std::path::Path;

/// True when the file at `path` differs from what the index holds for it. A file with no `record` is stale: an
/// indexable file not yet indexed is behind the disk (server spec rule 35). That holds for indexable files only; a
/// file Tessera does not index is not stale, and screening it out before asking is the caller's job. With a record,
/// the file is stale when its indexed text (`indexed_hash_input` over its size and bytes, the oversize stamp for an
/// oversize file, as the index computes it) hashes to other than the recorded `content_hash` (rule 33's hash test);
/// its size and mtime are not consulted, so an edit that keeps both is still seen. With a record, a file gone from
/// disk is stale: nothing is at `path` (`symlink_metadata` fails with `NotFound`), or a component of `path` is a file
/// where a folder was (`NotADirectory`, as a checkout that turns a folder into a file leaves). Any other failure to
/// stat or read the file, a dangling symlink included, is not stale: there is no slice of it to get wrong.
pub fn is_stale(sources: &dyn SourceRead, record: Option<&FileRecord>, path: &Path) -> bool {
    let Some(record) = record else {
        return true;
    };
    let source = match sources.read_bounded_source(path) {
        Ok(source) => source,
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            // SourceRead follows links. A dangling link still has a directory entry.
            return std::fs::symlink_metadata(path).is_err_and(|err| {
                matches!(err.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory)
            });
        }
        Err(_) => return false,
    };
    let text = indexed_hash_input(source.stat.size, || {
        String::from_utf8_lossy(source.bytes.as_deref().unwrap_or_default()).into_owned()
    });
    hash_content(&text) != record.content_hash
}
