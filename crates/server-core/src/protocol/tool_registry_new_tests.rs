// codechi:test zit
use super::ToolRegistry;

#[test]
fn holds_no_tools() {
    assert_eq!(ToolRegistry::new().definitions().len(), 0);
}
