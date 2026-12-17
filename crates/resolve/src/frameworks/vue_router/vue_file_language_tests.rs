// codechi:test zut
use super::vue_file_language::vue_file_language;
use ::shared::Language;

// Fork vue-router.ts:209-213.
#[test]
fn zut_routes_file_extension_selects_language() {
    for (file, language) in [("x.vue", Language::Vue), ("x.ts", Language::Typescript), ("x.mts", Language::Typescript), ("x.cts", Language::Typescript), ("x.js", Language::Javascript), ("x.mjs", Language::Javascript)] {
        assert_eq!(vue_file_language(file), language);
    }
}
