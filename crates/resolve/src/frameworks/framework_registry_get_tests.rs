// codechi:test zit
use super::FrameworkRegistry;

#[test]
fn get_is_exact_and_unknown_names_have_no_resolver() {
    let registry = FrameworkRegistry::default();
    assert_eq!(registry.get("vapor").unwrap().name(), "vapor");
    assert!(registry.get("Vapor").is_none());
    assert!(registry.get("no-such-framework").is_none());
}
