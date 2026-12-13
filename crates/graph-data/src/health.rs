//! File diagnostics shared by graph reads and the store's filtered queries.
use shared_model::{missing_symbols, FileRecord};
use std::collections::BTreeMap;

fn marked(file: &FileRecord, code: &str) -> bool {
    file.errors.iter().flatten().any(|e| e.code.as_deref() == Some(code))
}

/// A warning marks a file without nodes or a parse failure as unsupported.
pub fn is_no_extractor(file: &FileRecord) -> bool {
    file.node_count == 0 && marked(file, "no_extractor") && missing_symbols(file).is_none()
}

/// Count fallback results even with nodes, after parse failures and unsupported files.
pub fn is_fallback_only(file: &FileRecord) -> bool {
    marked(file, "fallback_only") && missing_symbols(file).is_none() && !is_no_extractor(file)
}

/// Count a size warning only when the file has no nodes and no higher priority issue.
pub fn is_size_exceeded(file: &FileRecord) -> bool {
    file.node_count == 0
        && marked(file, "size_exceeded")
        && missing_symbols(file).is_none()
        && !is_no_extractor(file)
        && !is_fallback_only(file)
}

/// The text after the last `.` of `path`'s final component, ASCII-lowercased, with no leading dot (`rs`). `None`
/// when the name has no `.`, when its only `.` is the leading one (`.env`), or when it ends in a `.` (`foo.`).
pub fn extension_key(path: &str) -> Option<String> {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(0) | None => None,
        Some(dot) if dot + 1 == name.len() => None,
        Some(dot) => Some(name[dot + 1..].to_ascii_lowercase()),
    }
}

/// Each file's `extension_key`, counted; a file with no key is left out, so no entry is ever 0.
pub fn tally_by_extension<'a>(files: impl IntoIterator<Item = &'a FileRecord>) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for key in files.into_iter().filter_map(|file| extension_key(&file.path)) {
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}
