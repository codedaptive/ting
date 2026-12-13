//! `is_source_file`: whether discovery keeps a file, from its path alone.

use std::collections::HashMap;

use super::extension_language::extension_language;
use super::last_dot_extension::last_dot_extension;
use super::{is_erlang_app_file, is_play_routes_file};
use shared_model::Language;

/// Recognize supported names and custom extensions without consulting a project tree.
pub fn is_source_file(file_path: &str, overrides: Option<&HashMap<String, Language>>) -> bool {
    if is_play_routes_file(file_path) || is_erlang_app_file(file_path) {
        return true;
    }
    let Some(ext) = last_dot_extension(file_path) else {
        return false;
    };
    extension_language(&ext).is_some() || overrides.is_some_and(|map| map.contains_key(&ext))
}
