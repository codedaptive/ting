//! `is_file_stale_on_disk`: whether a file on disk differs from its index record (rule 33's hash test) or is gone.

use ::server_core::projects::ProjectHandle;
use ::tool_support::completeness::stale_files;
use ::tool_support::project::IndexedProject;

/// The fork's `isFileStaleOnDisk` (fork #1474), by spec rule 33's hash test: true when the index holds a record for
/// `rel_path` and `stale_files` lists it, so node's stale flag agrees with an answer's stale files. That is an indexed
/// file inside the root whose content hash (`hash_content` of `indexed_hash_input`, as the index computes it) is not
/// the recorded one, whatever its size and mtime, or an indexed file gone from disk. A file with no record, a path
/// outside the root, or a file that is there but cannot be read is not stale: there is no slice of it to get wrong.
/// The fork skips the hash when size and mtime match and caches each answer for two seconds; this hashes on every
/// call.
pub fn is_file_stale_on_disk(project: &IndexedProject, rel_path: &str) -> bool {
    let Ok(Some(record)) = project.graph().store().file_by_path(rel_path) else {
        return false;
    };
    !stale_files(project.root(), std::slice::from_ref(&record)).is_empty()
}
