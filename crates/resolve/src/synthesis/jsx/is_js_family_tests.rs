// codechi:test zut
use ::shared::Language;

use super::is_js_family::is_js_family;

#[test]
fn the_four_script_languages_are_the_js_family() {
    // 4fdda779 callback-synthesizer.ts:64: `['typescript', 'javascript', 'tsx', 'jsx']`.
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(is_js_family(language), "{language}");
    }
    for language in [Language::Vue, Language::Svelte, Language::Python] {
        assert!(!is_js_family(language), "{language}");
    }
}
