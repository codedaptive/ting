use std::collections::HashMap;
use std::path::Path;

use crate::DiskFileSource;
use ::shared::Language;

pub fn detect_language(
    file_path: &str,
    source: Option<&str>,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> Language {
    super::detect_language_with(&DiskFileSource, file_path, source, overrides, root_dir)
}
