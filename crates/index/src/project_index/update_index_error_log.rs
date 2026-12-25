//! The detailed error log accompanying an index summary.

use ::shared::iso_utc;
use ::shared::Severity;
use crate::IndexResult;
use std::io;
use std::path::Path;

/// Maintains `errors.log` inside the owner-resolved data directory, without creating that directory.
/// Like the pinned fork, salvaged warnings retain a log but only hard errors enter its per-file detail.
pub fn update_index_error_log(data_dir: &Path, r: &IndexResult, now_ms: i64) -> io::Result<()> {
    if !data_dir.is_dir() || (!r.success && r.files_errored == 0 && r.files_indexed == 0) {
        return Ok(());
    }
    let log = data_dir.join(::store::location::ERRORS_LOG_FILE);
    if r.files_errored == 0 && !r.errors.iter().any(|e| e.code.as_deref() == Some("salvaged_stripped")) {
        return remove_error_log(&log);
    }
    std::fs::write(log, error_log_text(r, now_ms))
}

fn remove_error_log(log: &Path) -> io::Result<()> {
    match std::fs::remove_file(log) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

fn error_log_text(r: &IndexResult, now_ms: i64) -> String {
    let mut by_file: Vec<(&str, Vec<&str>)> = Vec::new();
    let mut no_file = Vec::new();
    for e in r.errors.iter().filter(|e| e.severity == Severity::Error) {
        if let Some(file) = e.file_path.as_deref().filter(|s| !s.is_empty()) {
            if let Some((_, messages)) = by_file.iter_mut().find(|(f, _)| *f == file) { messages.push(&e.message); }
            else { by_file.push((file, vec![&e.message])); }
        } else { no_file.push(e.message.as_str()); }
    }
    let mut text = format!("Ting Error Log - {}\n{} files with errors\n\n", iso_utc(now_ms), by_file.len());
    for (file, messages) in by_file {
        for message in messages { text.push_str(&format!("{file}: {message}\n")); }
    }
    for message in no_file { text.push_str(message); text.push('\n'); }
    text
}
