// codechi:test zut
use ::shared::Language;

use super::is_jsx_child_language::is_jsx_child_language;

#[test]
fn the_js_family_vue_and_svelte_are_child_languages() {
    // 4fdda779 callback-synthesizer.ts:2042: `[...JS_FAMILY, 'vue', 'svelte']`.
    for language in [Language::Typescript, Language::Jsx, Language::Vue, Language::Svelte] {
        assert!(is_jsx_child_language(language), "{language}");
    }
    for language in [Language::Swift, Language::Java] {
        assert!(!is_jsx_child_language(language), "{language}");
    }
}
