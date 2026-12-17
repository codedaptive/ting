//! `is_config_language`: whether a language's files hold configuration values.

use ::shared_model::Language;

/// The fork's `CONFIG_LEAF_LANGUAGES`: YAML and properties, whose values the tools never print (fork #383).
pub fn is_config_language(language: Language) -> bool {
    matches!(language, Language::Yaml | Language::Properties)
}
