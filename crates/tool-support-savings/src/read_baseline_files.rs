//! `read_baseline_files`: the files a tokens-saved baseline may credit, read from disk.
//! No sibling test: it reads files on disk. The tests of crates/tessera/tests/tools/tool_tokens_saved_baseline.rs and
//! tool_tokens_saved_line.rs prove it.

use std::path::Path;

use tool_support_revision::bytes_hash;

/// At most this many files are offered for credit per answer (server spec rule 25).
const BASELINE_FILES: usize = 8;

/// The first `BASELINE_FILES` distinct `files` (index-relative paths, in the answer's rank order), each read under
/// `root`: its path, the SHA-256 lowercase hex of its bytes (`bytes_hash`) and its characters, counted as Unicode
/// scalar values of its text read as lossy UTF-8. A file that cannot be read is left out.
pub(crate) fn read_baseline_files(root: &Path, files: &[String]) -> Vec<(String, String, usize)> {
    let mut distinct: Vec<&String> = Vec::new();
    for path in files {
        if distinct.len() == BASELINE_FILES {
            break;
        }
        if !distinct.contains(&path) {
            distinct.push(path);
        }
    }
    distinct
        .into_iter()
        .filter_map(|path| {
            let bytes = std::fs::read(root.join(path)).ok()?;
            Some((path.clone(), bytes_hash(&bytes), String::from_utf8_lossy(&bytes).chars().count()))
        })
        .collect()
}
