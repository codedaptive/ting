//! Read failures are tool failures. A deleted indexed file is the one missing-source exception.
use crate::FileSnapshot;
use source_hash::hash_content;
use source_hash::indexed_hash_input;
use std::path::{Component, Path};
use tool_explore_dedup::file_fingerprint;
use tool_protocol::ProjectHandle;

/// Read the full UTF-8 source and fingerprint the exact text shown. Compare the same bytes to the
/// index using its size stamp above the indexing limit. Unindexed files have no stale record.
/// A deleted indexed path contributes an empty stale section under rule 55. Reject escapes and
/// unreadable entries, including dangling links, even when the index has a record for them.
pub fn read_explore_file(project: &dyn ProjectHandle, path: &str) -> Result<FileSnapshot, String> {
    let record = project.graph().file_by_path(path).map_err(|e| e.to_string())?;
    let sources = project.sources();
    let root = project.root();
    let Some(full) = sources.path_within_root(root, path) else {
        let relative = Path::new(path).components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir));
        if record.is_some() && relative && sources.entry_missing(&root.join(path)) {
            return Ok(FileSnapshot { text: String::new(), fingerprint: file_fingerprint(""), stale: true });
        }
        return Err(format!("source file `{path}` is missing, unreadable or outside the project root"));
    };
    let bytes = sources.read_unbounded_source(&full).map_err(|e| format!("reading source `{path}`: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("reading source `{path}` as UTF-8: {e}"))?;
    let stale = record.is_some_and(|r| {
        hash_content(&indexed_hash_input(text.len() as u64, || text.clone())) != r.content_hash
    });
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot { text, fingerprint, stale })
}
