//! Read failures are tool failures; no graph or filesystem error is disguised as a successful miss.
use crate::FileSnapshot;
use graph_disk::path_within_root;
use tool_protocol::ProjectHandle;
use tool_explore_dedup::file_fingerprint;
use tool_support_revision::is_stale;
use tool_support_state::stale_files;

/// The disk text of `path` under the project root, its fingerprint, and whether it is stale: an indexed file whose
/// disk text fails rule 33's hash test against its record (`is_stale`), whatever its size and mtime. A file with no
/// record is not stale here. An indexed file gone from disk (a relative path inside the root that `stale_files` lists:
/// nothing at it, or a file where one of its folders was, as a checkout that deletes it or turns a folder into a file
/// leaves) is stale with empty text, so the answer leaves its source out and lists it stale (SPEC-codegraph-server
/// rule 55). A path outside the root, or missing with no record, is a failure.
pub fn read_explore_file(project: &dyn ProjectHandle, path: &str) -> Result<FileSnapshot, String> {
    let record = project.graph().file_by_path(path).map_err(|e| e.to_string())?;
    let Some(full) = path_within_root(project.root(), path) else {
        return match record {
            Some(record) if !stale_files(project.root(), std::slice::from_ref(&record)).is_empty() => {
                Ok(FileSnapshot { text: String::new(), fingerprint: file_fingerprint(""), stale: true })
            }
            _ => Err(format!("source file `{path}` is missing, unreadable or outside the project root")),
        };
    };
    // Explore can show files larger than the indexer's limit. Preserve the original read and
    // operating system diagnostic for paths the bounded source API cannot represent.
    let bytes = match project.sources().read_bounded_source(&full) {
        Ok(source) => Ok(source.bytes),
        Err(error) if error.kind() == std::io::ErrorKind::InvalidInput => Ok(None),
        Err(error) => Err(error),
    }
    .and_then(|bytes| bytes.map_or_else(|| std::fs::read(&full), Ok))
    .map_err(|e| format!("reading source `{path}`: {e}"))?;
    let text = String::from_utf8(bytes).map_err(|e| format!("reading source `{path}` as UTF-8: {e}"))?;
    let stale = record.is_some_and(|r| is_stale(Some(&r), &full));
    let fingerprint = file_fingerprint(&text);
    Ok(FileSnapshot { text, fingerprint, stale })
}
