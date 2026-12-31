// codechi:test zit
use super::ToolRegistry;

#[test]
fn default_is_the_empty_registry() {
    assert!(ToolRegistry::default().definitions().is_empty());
}
