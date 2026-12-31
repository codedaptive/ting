use std::path::{Path, PathBuf};

use super::strip_win32_namespace_prefix_wide::strip_win32_namespace_prefix_wide;

pub fn strip_win32_namespace_prefix(path: &Path) -> PathBuf {
    #[cfg(windows)]
    {
        use std::ffi::OsString;
        use std::os::windows::ffi::{OsStrExt, OsStringExt};

        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        PathBuf::from(OsString::from_wide(&strip_win32_namespace_prefix_wide(&units)))
    }
    #[cfg(not(windows))]
    {
        let Some(text) = path.to_str() else {
            return path.to_path_buf();
        };
        let units: Vec<u16> = text.encode_utf16().collect();
        String::from_utf16(&strip_win32_namespace_prefix_wide(&units))
            .map(PathBuf::from)
            .unwrap_or_else(|_| path.to_path_buf())
    }
}
