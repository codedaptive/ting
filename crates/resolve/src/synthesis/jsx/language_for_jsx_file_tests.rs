// codechi:test zut
use ::shared::Language;

use super::language_for_jsx_file::language_for_jsx_file;

#[test]
fn the_extension_names_the_language() {
    // 4fdda779 callback-synthesizer.ts:2059-2066.
    let cases = [
        ("a.tsx", Language::Tsx),
        ("a.ts", Language::Typescript),
        ("a.cts", Language::Typescript),
        ("a.mts", Language::Typescript),
        ("a.jsx", Language::Jsx),
        ("a.vue", Language::Vue),
        ("a.svelte", Language::Svelte),
    ];
    for (file, language) in cases {
        assert_eq!(language_for_jsx_file(file), language, "{file}");
    }
}

#[test]
fn anything_else_is_javascript() {
    // 4fdda779 callback-synthesizer.ts:2065.
    for file in ["a.js", "a.mjs", "a.astro"] {
        assert_eq!(language_for_jsx_file(file), Language::Javascript, "{file}");
    }
}
