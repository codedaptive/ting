use std::iter::once;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

pub fn wide_name(path: &Path) -> Vec<u16> {
    path.as_os_str().encode_wide().chain(once(0)).collect()
}
