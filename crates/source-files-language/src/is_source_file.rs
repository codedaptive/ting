//! `is_source_file`: whether discovery keeps a file, from its path alone.

use std::collections::HashMap;
use std::path::Path;

use super::extension_language::extension_language;
use super::last_dot_extension::last_dot_extension;
use super::{is_erlang_app_file, is_play_routes_file, is_shopify_liquid_json};
use ::shared::Language;

/// The fork's `isSourceFile`: a Play routes file, a Shopify theme's JSON template (only with `root_dir`), an OTP
/// `.app`/`.app.src` file, or a file whose extension is in `EXTENSION_MAP` or in `overrides` (the project's custom
/// extension map). Derived from the same map as `detect_language`, so what is indexed and how it parses never
/// drift apart.
pub fn is_source_file(
    file_path: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> bool {
    if is_play_routes_file(file_path) || is_shopify_liquid_json(file_path, root_dir) || is_erlang_app_file(file_path) {
        return true;
    }
    let Some(ext) = last_dot_extension(file_path) else {
        return false;
    };
    extension_language(&ext).is_some() || overrides.is_some_and(|map| map.contains_key(&ext))
}
