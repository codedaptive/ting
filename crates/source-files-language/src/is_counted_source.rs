use std::collections::HashMap;
use std::path::Path;

use super::{is_code_file, is_source_file};
use ::shared::Language;

pub fn is_counted_source(
    path: &str,
    overrides: Option<&HashMap<String, Language>>,
    root: Option<&Path>,
) -> bool {
    is_source_file(path, overrides, root) || is_code_file(path)
}
