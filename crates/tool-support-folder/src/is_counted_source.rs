//! `is_counted_source`: whether rule 46 counts a path not in the index as a source file.

use std::collections::HashMap;
use std::path::Path;

use ::shared_model::Language;
use ::source_model::is_code_file;
use source_api::SourceLanguage;

/// SPEC-ting-server rule 46's source file: one discovery keeps (`is_source_file` with the project's custom
/// extensions `overrides` and, for a Shopify theme's JSON templates, the project `root`), or one whose extension
/// GitHub Linguist lists as a programming language (`is_code_file`).
pub(crate) fn is_counted_source(
    path: &str,
    overrides: Option<&HashMap<String, Language>>,
    context: Option<(&dyn SourceLanguage, &Path)>,
) -> bool {
    let accepted = match context {
        Some((sources, root)) => sources.is_source_file(root, path, overrides),
        None => source_model::is_source_file(path, overrides),
    };
    accepted || is_code_file(path)
}
