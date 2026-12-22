use std::collections::HashMap;
use std::path::Path;

use crate::language::{extensionless, is_source_file_with};
use ::shared::{FileSource, Language};

pub(super) fn is_unnamed_source_with(
    files: &dyn FileSource,
    lossy_path: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> bool {
    !extensionless(lossy_path) && is_source_file_with(files, lossy_path, overrides, root_dir)
}
