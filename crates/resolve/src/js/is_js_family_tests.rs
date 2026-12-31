// codechi:test zut
use crate::js::is_js_family;
use ::shared::Language;

/// Fork name-matcher.ts:4298: typescript, tsx, javascript, jsx, vue, svelte, astro.
#[test]
fn js_family_languages() {
    let family = [
        Language::Typescript,
        Language::Tsx,
        Language::Javascript,
        Language::Jsx,
        Language::Vue,
        Language::Svelte,
        Language::Astro,
    ];
    for language in family {
        assert!(is_js_family(language), "{language:?}");
    }
}

/// Fork name-matcher.ts:4298: ArkTS and every other language are outside the family.
#[test]
fn other_languages() {
    for language in [Language::Arkts, Language::Go, Language::Php, Language::Python, Language::Lua, Language::C] {
        assert!(!is_js_family(language), "{language:?}");
    }
}
