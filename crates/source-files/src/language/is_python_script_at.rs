use std::path::Path;

use super::python_shebang;
use crate::limits::MAX_SOURCE_FILE_SIZE_BYTES;
use ::shared::FileSource;

pub(crate) fn is_python_script_at(files: &dyn FileSource, path: &Path) -> bool {
    let Ok(read) = files.read_file(path, MAX_SOURCE_FILE_SIZE_BYTES) else {
        return false;
    };
    read.bytes
        .as_deref()
        .and_then(|bytes| bytes.split(|&byte| byte == b'\n').next())
        .and_then(|line| std::str::from_utf8(line).ok())
        .is_some_and(python_shebang)
}
