// codechi:test zut
use super::is_js_super_call_language::is_js_super_call_language;
use ::shared::Language;

// Fork js-super-calls.ts:21: typescript, tsx, javascript, jsx.
#[test]
fn zut_the_four_super_call_languages() {
    for language in [Language::Typescript, Language::Tsx, Language::Javascript, Language::Jsx] {
        assert!(is_js_super_call_language(language), "{language:?}");
    }
}

// Vue, Svelte and Astro are JS family but not in SUPER_CALL_LANGUAGES.
#[test]
fn zut_other_languages_are_not() {
    for language in [Language::Vue, Language::Svelte, Language::Astro, Language::Python, Language::Java] {
        assert!(!is_js_super_call_language(language), "{language:?}");
    }
}
