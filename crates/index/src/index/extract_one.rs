use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use super::extract_one_with::extract_one_with;
use super::FileBundle;
use ::source_files::DiskFileSource;
use ::extract_base::ExtractCancel;
use ::resolve::frameworks::FrameworkResolver;
use ::shared::Language;

pub fn extract_one(
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: &[Arc<dyn FrameworkResolver>],
) -> FileBundle {
    extract_one_with(&DiskFileSource, root, file_path, overrides, indexed_at, frameworks, &ExtractCancel::new())
}
