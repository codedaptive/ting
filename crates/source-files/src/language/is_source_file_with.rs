use std::collections::HashMap;
use std::path::Path;

use super::extension_language::extension_language;
use super::last_dot_extension::last_dot_extension;
use super::{is_erlang_app_file, is_play_routes_file, is_python_script_with, is_shopify_liquid_json_with};
use ::shared::{FileSource, Language};

pub fn is_source_file_with(
    files: &dyn FileSource,
    file_path: &str,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> bool {
    if is_play_routes_file(file_path)
        || is_shopify_liquid_json_with(files, file_path, root_dir)
        || is_erlang_app_file(file_path)
    {
        return true;
    }
    last_dot_extension(file_path).is_some_and(|ext| {
        extension_language(&ext).is_some() || overrides.is_some_and(|map| map.contains_key(&ext))
    }) || is_python_script_with(files, file_path, root_dir)
}
