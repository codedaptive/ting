//! `extract_one`: read, hash and extract one file of a cold build into a `FileBundle`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use crate::extract_one_with::extract_one_with;
use crate::file_bundle::FileBundle;
use ::extract_base::ExtractCancel;
use ::resolve_framework_api::FrameworkResolver;
use ::shared::Language;

/// `extract_one_with` with a token nothing sets: the file's extraction is never cancelled.
pub fn extract_one(
    root: &Path,
    file_path: &str,
    overrides: &HashMap<String, Language>,
    indexed_at: i64,
    frameworks: &[Arc<dyn FrameworkResolver>],
) -> FileBundle {
    extract_one_with(root, file_path, overrides, indexed_at, frameworks, &ExtractCancel::new())
}
