// codechi:test zit
use super::ToolRegistry;

#[test]
fn a_new_registry_is_empty() {
    let registry = ToolRegistry::new();
    assert!(registry.definitions().is_empty());
    assert!(registry.get("explore").is_none());
}
