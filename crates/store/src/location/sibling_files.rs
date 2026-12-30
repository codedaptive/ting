use std::io;
use std::path::{Path, PathBuf};

pub(super) fn sibling_files(path: &Path, keep: impl Fn(&Path) -> bool) -> io::Result<Vec<PathBuf>> {
    let folder = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let entries = match folder.read_dir() {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = path.with_file_name(entry.file_name());
        if keep(&path) && entry.file_type()?.is_file() {
            files.push(path);
        }
    }
    Ok(files)
}
