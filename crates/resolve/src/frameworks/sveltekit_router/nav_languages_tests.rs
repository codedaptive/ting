// codechi:test zut
use super::nav_languages::NAV_LANGUAGES;
use ::shared::Language;

// Fork frameworks/sveltekit-router.ts:45: `['typescript', 'javascript', 'svelte']`, in that order.
#[test]
fn zut_navigation_languages_are_typescript_javascript_svelte() {
    assert_eq!(NAV_LANGUAGES, [Language::Typescript, Language::Javascript, Language::Svelte]);
}
