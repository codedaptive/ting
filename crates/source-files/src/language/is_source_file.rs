use std::collections::HashMap;
use std::path::Path;

use crate::DiskFileSource;
use ::shared::Language;

pub fn is_source_file(
    file_path: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> bool {
    super::is_source_file_with(&DiskFileSource, file_path, overrides, root_dir)
}
