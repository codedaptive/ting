use std::collections::HashMap;
use std::path::Path;

use super::extension_language::extension_language;
use super::last_dot_extension::last_dot_extension;
use super::looks_like_cpp::looks_like_cpp;
use super::looks_like_objc::looks_like_objc;
use super::looks_like_pascal_include::looks_like_pascal_include;
use super::{extensionless, is_python_script_with, python_shebang};
use super::{has_flow_pragma, is_erlang_app_file, is_play_routes_file, is_shopify_liquid_json_with};
use ::shared::{FileSource, Language};

pub fn detect_language_with(
    files: &dyn FileSource,
    file_path: &str,
    source: Option<&str>,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> Language {
    if is_play_routes_file(file_path) {
        return Language::Yaml;
    }
    let ext = last_dot_extension(file_path).unwrap_or_else(|| file_path.to_lowercase());
    if is_shopify_liquid_json_with(files, file_path, root_dir) {
        return Language::Liquid;
    }
    if is_erlang_app_file(file_path) {
        return Language::Erlang;
    }
    let overridden = overrides.and_then(|map| map.get(&ext)).copied();
    let language = overridden.or_else(|| extension_language(&ext)).unwrap_or(Language::Unknown);
    if language == Language::Unknown
        && extensionless(file_path)
        && source.map_or_else(|| is_python_script_with(files, file_path, root_dir), python_shebang)
    {
        return Language::Python;
    }
    let Some(source) = source.filter(|text| !text.is_empty()) else {
        return language;
    };

    refine_language(language, source, &ext, overridden.is_some())
}

fn refine_language(language: Language, source: &str, ext: &str, overridden: bool) -> Language {
    if matches!(language, Language::Javascript | Language::Jsx) && has_flow_pragma(source) {
        return Language::Tsx;
    }
    if language == Language::C && ext == ".h" {
        if looks_like_cpp(source) {
            return Language::Cpp;
        }
        if looks_like_objc(source) {
            return Language::Objc;
        }
    }
    if language == Language::Php && ext == ".inc" && !overridden && looks_like_pascal_include(source) {
        return Language::Pascal;
    }
    language
}
