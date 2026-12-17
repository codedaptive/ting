// codechi:test zut
use super::vue_nav_verb::vue_nav_verb;

// Fork vue-router.ts:303-310; __tests__/vue-router.test.ts:89-104.
#[test]
fn zut_router_and_nuxt_calls_return_their_verbs() {
    for (name, verb) in [("router.push", "push"), ("router.replace", "replace"), ("this.$router.push", "push"), ("$router.replace", "replace"), ("navigateTo", "navigateTo")] {
        assert_eq!(vue_nav_verb(name), Some(verb));
    }
}

#[test]
fn zut_array_and_bare_calls_are_not_navigation() {
    for name in ["push", "replace", "items.push", "list.replace", "go", "back"] {
        assert_eq!(vue_nav_verb(name), None);
    }
}
