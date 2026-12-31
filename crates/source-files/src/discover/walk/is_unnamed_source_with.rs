use std::collections::HashMap;
use std::path::Path;

use crate::language::{extensionless, is_python_script_at, is_source_file_with};
use ::shared::{FileSource, Language};

pub(super) fn is_unnamed_source_with(
    files: &dyn FileSource,
    lossy_path: &str,
    raw: Option<&Path>,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> bool {
    if extensionless(lossy_path) {
        return raw.is_some_and(|path| is_python_script_at(files, path));
    }
    is_source_file_with(files, lossy_path, overrides, root_dir)
}
