// codechi:test zut
use super::component_of::component_of;

// Fork vue-router.ts:198-207.
#[test]
fn zut_lazy_tail_identifier_and_invalid_component() {
    let lazy = component_of("() => import('@/views/login/index.vue')").unwrap();
    assert_eq!(lazy.component, "index");
    assert_eq!(lazy.spec.as_deref(), Some("@/views/login/index.vue"));
    let ident = component_of("  Profile  ").unwrap();
    assert_eq!(ident.component, "Profile");
    assert_eq!(ident.spec, None);
    assert_eq!(component_of("profile.value"), None);
}
