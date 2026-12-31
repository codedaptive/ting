// codechi:test zut
use super::is_line_only_language::is_line_only_language;
use ::shared::Language;

#[test]
fn line_only_languages_are_exactly_the_fork_set() {
    for lang in [
        Language::Vue,
        Language::Svelte,
        Language::Astro,
        Language::Razor,
        Language::Cfml,
        Language::Cobol,
        Language::Dart,
        Language::Xml,
    ] {
        assert!(is_line_only_language(lang), "{lang:?}");
    }
    for lang in [
        Language::Typescript,
        Language::Javascript,
        Language::Rust,
        Language::Python,
        Language::Cfscript,
        Language::Cfquery,
        Language::Liquid,
        Language::Unknown,
    ] {
        assert!(!is_line_only_language(lang), "{lang:?}");
    }
}
