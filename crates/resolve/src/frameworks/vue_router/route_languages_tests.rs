// codechi:test zut
use super::route_languages::ROUTE_LANGUAGES;
use ::shared::Language;

// Fork vue-router.ts:69.
#[test]
fn zut_vue_navigation_languages_match_the_fork() {
    assert_eq!(ROUTE_LANGUAGES, [Language::Typescript, Language::Javascript, Language::Vue]);
}
