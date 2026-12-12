use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

const SAVINGS_LOG_BOUND: u64 = 16 * 1024 * 1024;

pub fn append_savings_line(state_dir: &Path, line: &str) {
    let _ = append_bounded(state_dir, line, SAVINGS_LOG_BOUND);
}

pub(super) fn append_bounded(state_dir: &Path, line: &str, bound: u64) -> io::Result<()> {
    fs::create_dir_all(state_dir)?;
    let log = state_dir.join("savings.jsonl");
    match log.symlink_metadata() {
        Ok(meta) => {
            if !meta.is_file() {
                return Ok(());
            }
            #[cfg(windows)]
            if std::os::windows::fs::MetadataExt::file_attributes(&meta) & 0x400 != 0 {
                return Ok(());
            }
            if meta.len().saturating_add(u64::try_from(line.len()).unwrap_or(u64::MAX)) > bound {
                fs::rename(&log, state_dir.join("savings.jsonl.1"))?;
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error),
    }
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.create(true).append(true).open(log)?.write_all(line.as_bytes())
}
