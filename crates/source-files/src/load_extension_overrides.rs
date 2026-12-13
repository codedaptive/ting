//! The project's validated extension-to-language overrides.

use std::collections::HashMap;
use std::path::Path;

use shared_model::Language;

use crate::load_parsed_config::load_parsed_config;

/// Owned lowercase `.ext` overrides, shared-mtime-cached across every field. Missing or invalid config is empty.
/// At the point of use these take precedence over the built-in extension map.
pub fn load_extension_overrides(root: &Path) -> HashMap<String, Language> {
    load_parsed_config(root).scan.overrides
}
