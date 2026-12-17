// codechi:test zut
//! `is_object_literal_language`: the fork's OBJECT_LITERAL_LANGUAGES (name-matcher.ts:15396).

use super::is_object_literal_language::is_object_literal_language;
use ::shared::Language;

#[test]
fn zut_object_literal_languages_are_the_script_family_and_arkts() {
    for (language, expected) in [
        (Language::Typescript, true),
        (Language::Tsx, true),
        (Language::Javascript, true),
        (Language::Jsx, true),
        (Language::Arkts, true),
        (Language::Vue, true),
        (Language::Svelte, true),
        (Language::Astro, true),
        (Language::Python, false),
        (Language::Cfscript, false),
    ] {
        assert_eq!(is_object_literal_language(language), expected, "{language:?}");
    }
}
