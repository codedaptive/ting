//! File diagnostics shared by graph reads and the store's filtered queries.
use shared_model::{missing_symbols, FileRecord};
use std::collections::BTreeMap;

fn marked(file: &FileRecord, code: &str) -> bool {
    file.errors.iter().flatten().any(|e| e.code.as_deref() == Some(code))
}

/// The indexer's `kernel_error_entry` writes `no_extractor` when neither the kernel nor a
/// hand-written extractor supports the language.
/// Count it only for files without nodes or a parse failure.
pub fn is_no_extractor(file: &FileRecord) -> bool {
    file.node_count == 0 && marked(file, "no_extractor") && missing_symbols(file).is_none()
}

/// `build_file_record` writes `fallback_only` when only the fallback walker ran.
/// Count it even with nodes, after parse failures and unsupported files.
pub fn is_fallback_only(file: &FileRecord) -> bool {
    marked(file, "fallback_only") && missing_symbols(file).is_none() && !is_no_extractor(file)
}

/// The source reader calls `size_exceeded_error` to record `size_exceeded` when a file exceeds its size limit.
/// Count only files with no nodes and no higher priority issue. SPEC rule 46 counts only source
/// files, so callers check the full path, including extensionless names, before reporting it.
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
