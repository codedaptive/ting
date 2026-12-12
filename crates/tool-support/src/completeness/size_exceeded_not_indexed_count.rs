use std::collections::HashMap;
use std::path::Path;

use ::shared::Language;
use ::source_files::is_counted_source;
use ::store::{FileReads, StoreError};

pub fn size_exceeded_not_indexed_count(
    files: &dyn FileReads,
    overrides: Option<&HashMap<String, Language>>,
    root: &Path,
) -> Result<usize, StoreError> {
    Ok(files.size_exceeded_paths()?.iter().filter(|path| is_counted_source(path, overrides, Some(root))).count())
}
