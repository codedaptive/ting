//! Detect source languages with an optional project root for Shopify markers.

use shared_model::Language;
use std::collections::HashMap;
use std::path::Path;

fn markers(root: Option<&Path>) -> impl Fn(&str) -> bool + '_ {
    move |marker| root.is_some_and(|dir| dir.join(marker).exists())
}

/// Check theme templates before applying the name, overrides and content rules.
pub fn detect_language(
    file_path: &str,
    source: Option<&str>,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> Language {
    source_model::project_language(file_path, source, overrides, markers(root_dir))
}

/// Accept theme templates in addition to ordinary source names.
pub fn is_source_file(file_path: &str, overrides: Option<&HashMap<String, Language>>, root_dir: Option<&Path>) -> bool {
    source_model::project_source(file_path, overrides, markers(root_dir))
}
