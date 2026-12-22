use std::path::Path;

use super::{extensionless, python_shebang};
use crate::limits::MAX_SOURCE_FILE_SIZE_BYTES;
use ::shared::FileSource;

pub(crate) fn is_python_script_with(files: &dyn FileSource, file_path: &str, root_dir: Option<&Path>) -> bool {
    let Some(root) = root_dir.filter(|_| extensionless(file_path)) else {
        return false;
    };
    let Ok(read) = files.read_file(&root.join(file_path), MAX_SOURCE_FILE_SIZE_BYTES) else {
        return false;
    };
    read.bytes
        .as_deref()
        .and_then(|bytes| bytes.split(|&byte| byte == b'\n').next())
        .and_then(|line| std::str::from_utf8(line).ok())
        .is_some_and(python_shebang)
}
