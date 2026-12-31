use std::path::{Path, PathBuf};

pub(crate) fn raw_path(base: &Path, rel: &[u8]) -> PathBuf {
    if rel.is_empty() {
        return base.to_path_buf();
    }
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        base.join(std::ffi::OsStr::from_bytes(rel))
    }
    #[cfg(not(unix))]
    {
        base.join(String::from_utf8_lossy(rel).as_ref())
    }
}
