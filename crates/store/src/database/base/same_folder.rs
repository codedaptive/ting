use std::path::Path;

use shared::sensitive_path::strip_win32_namespace_prefix;

pub(in crate::database) fn same_folder(a: &str, b: &str) -> bool {
    strip_win32_namespace_prefix(Path::new(a)).as_os_str()
        == strip_win32_namespace_prefix(Path::new(b)).as_os_str()
}
