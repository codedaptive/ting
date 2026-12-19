use super::append_line;
use std::fs;
use std::io;
use std::path::Path;

pub fn append_bounded(dir: &Path, names: [&str; 2], line: &str, bound: u64) -> io::Result<()> {
    let [previous, current] = names;
    let log = dir.join(current);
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
                fs::rename(&log, dir.join(previous))?;
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (),
        Err(error) => return Err(error),
    }
    append_line(&log, line)
}
