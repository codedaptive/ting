//! `detect_language`: the language a file is parsed as, from its path and, when given, its source.

use std::collections::HashMap;
use std::path::Path;

use super::extension_language::extension_language;
use super::last_dot_extension::last_dot_extension;
use super::looks_like_cpp::looks_like_cpp;
use super::looks_like_objc::looks_like_objc;
use super::looks_like_pascal_include::looks_like_pascal_include;
use super::{has_flow_pragma, is_erlang_app_file, is_play_routes_file, is_shopify_liquid_json};
use ::shared::Language;

/// The fork's `detectLanguage` (`src/extraction/grammars.ts`).
///
/// In order: a Play `conf/routes` file is `yaml` (no grammar; the Play resolver reads it); a Shopify theme's JSON
/// template is `liquid` (only with `root_dir`, the project root `file_path` is relative to); an OTP `.app`/`.app.src`
/// file is `erlang`; otherwise the extension, through `overrides` (the project's custom extension map, which wins)
/// and then `EXTENSION_MAP`, else `unknown`. With `source`, three answers are refined: a Flow-typed `.js`/`.jsx`
/// reads as `tsx`, a `.h` holding C++ or Objective-C reads as that, and an `.inc` that looks like a Pascal include
/// reads as `pascal` unless `overrides` maps `.inc`. An empty `source` counts as none, as it does in the fork.
pub fn detect_language(
    file_path: &str,
    source: Option<&str>,
    overrides: Option<&HashMap<String, Language>>,
    root_dir: Option<&Path>,
) -> Language {
    if is_play_routes_file(file_path) {
        return Language::Yaml;
    }
    // No dot: the fork's `slice(lastIndexOf('.'))` keeps the whole path, which a map entry can only match by accident.
    let ext = last_dot_extension(file_path).unwrap_or_else(|| file_path.to_lowercase());
    if is_shopify_liquid_json(file_path, root_dir) {
        return Language::Liquid;
    }
    if is_erlang_app_file(file_path) {
        return Language::Erlang;
    }
    let overridden = overrides.and_then(|map| map.get(&ext)).copied();
    let language = overridden.or_else(|| extension_language(&ext)).unwrap_or(Language::Unknown);
    let Some(source) = source.filter(|text| !text.is_empty()) else {
        return language;
    };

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
    if language == Language::Php && ext == ".inc" && overridden.is_none() && looks_like_pascal_include(source) {
        return Language::Pascal;
    }
    language
}
