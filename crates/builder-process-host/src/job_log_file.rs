use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The fork's `JobLogFile`: each line appended to `file` with its newline; once the file is past `rotate_at` bytes
/// (the fork's 4 MiB) it is moved to `<file>.1`, replacing an older one, and a new file starts. A file already past
/// the bound when this is made is moved first. A line that cannot be written, or a move that fails, never stops
/// the builder: the line is lost, or the file goes on growing rather than losing lines.
pub(crate) fn job_log_file(file: PathBuf, rotate_at: u64) -> Arc<dyn Fn(&str) + Send + Sync> {
    let mut bytes = std::fs::metadata(&file).map_or(0, |meta| meta.len());
    if bytes > rotate_at && rotate(&file) {
        bytes = 0;
    }
    let bytes = Mutex::new(bytes);
    Arc::new(move |line: &str| {
        let mut bytes = bytes.lock().unwrap_or_else(|e| e.into_inner());
        let text = format!("{line}\n");
        let appended =
            OpenOptions::new().create(true).append(true).open(&file).and_then(|mut f| f.write_all(text.as_bytes()));
        if appended.is_err() {
            return;
        }
        *bytes += text.len() as u64;
        if *bytes > rotate_at && rotate(&file) {
            *bytes = 0;
        }
    })
}

/// Moves `file` to `<file>.1`; whether it moved.
fn rotate(file: &Path) -> bool {
    let mut old = file.as_os_str().to_owned();
    old.push(".1");
    std::fs::rename(file, PathBuf::from(old)).is_ok()
}
