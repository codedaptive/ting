// codechi:test zut
//! `is_esm_family`.

use super::is_esm_family::is_esm_family;
use ::shared::Language;

/// Fork name-matcher.ts:1921.
#[test]
fn esm_family_languages() {
    let rows = [
        (Language::Typescript, true),
        (Language::Tsx, true),
        (Language::Javascript, true),
        (Language::Jsx, true),
        (Language::Arkts, true),
        (Language::Vue, false),
        (Language::Svelte, false),
        (Language::Python, false),
    ];
    for (language, expected) in rows {
        assert_eq!(is_esm_family(language), expected, "{language:?}");
    }
}
