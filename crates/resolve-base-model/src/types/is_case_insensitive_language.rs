//! `is_case_insensitive_language`: do this language's identifiers resolve regardless of case?

use ::shared_model::Language;

/// True for the languages whose identifiers resolve regardless of case (fork `CASE_INSENSITIVE_LANGUAGES`,
/// name-matcher.ts:4302).
pub fn is_case_insensitive_language(language: Language) -> bool {
    matches!(
        language,
        Language::Php
            | Language::Pascal
            | Language::Cfml
            | Language::Cfscript
            | Language::Cfquery
            | Language::Cobol
            | Language::Vbnet
    )
}
