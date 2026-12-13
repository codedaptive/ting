//! Append a complete JSON line, keeping the latest thirty lines through an atomic replacement.

use super::{WindowRecord, MAINTENANCE_RECORD_FILE};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// Replaces the log with the new record and up to 29 preceding lines; returns any I/O error.
pub fn append_window_record(state_dir: &Path, record: &WindowRecord) -> io::Result<()> {
    let path = state_dir.join(MAINTENANCE_RECORD_FILE);
    let existing = match fs::read_to_string(&path) {
        Ok(existing) => existing,
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error),
    };
    let mut lines: Vec<_> = existing.lines().rev().take(29).collect();
    lines.reverse();
    let mut data = lines.join("\n");
    if !data.is_empty() {
        data.push('\n');
    }
    data.push_str(&serde_json::to_string(record).map_err(io::Error::other)?);
    data.push('\n');

    // A sibling temp file makes rename atomic; create_new keeps a stale temp from being overwritten.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let temp = state_dir.join(format!(".maintenance-{}-{}.tmp", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&temp)?;
    let result = file.write_all(data.as_bytes()).and_then(|()| fs::rename(&temp, &path));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}
