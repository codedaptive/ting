use std::path::Path;

pub fn file_identity(path: &Path) -> Option<(u64, u64)> {
    let metadata = path.metadata().ok().filter(|m| m.is_file())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Some((metadata.dev(), metadata.ino()))
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        Some((0, 0))
    }
}
