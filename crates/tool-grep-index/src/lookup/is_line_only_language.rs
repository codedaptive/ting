use shared_model::Language;

/// Port of grep-core.ts `LINE_ONLY_LANGUAGES`, whose stored columns cannot rank hits.
pub fn is_line_only_language(language: Language) -> bool {
    matches!(
        language,
        Language::Vue
            | Language::Svelte
            | Language::Astro
            | Language::Razor
            | Language::Cfml
            | Language::Cobol
            | Language::Dart
            | Language::Xml
    )
}
