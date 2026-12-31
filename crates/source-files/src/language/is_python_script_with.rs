use std::path::Path;

use super::{extensionless, is_python_script_at};
use ::shared::FileSource;

pub(crate) fn is_python_script_with(files: &dyn FileSource, file_path: &str, root_dir: Option<&Path>) -> bool {
    let Some(root) = root_dir.filter(|_| extensionless(file_path)) else {
        return false;
    };
    is_python_script_at(files, &root.join(file_path))
}
