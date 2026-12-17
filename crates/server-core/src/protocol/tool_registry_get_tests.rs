// codechi:test zit
use super::fake_tool::{echo, FailingTool};
use super::ToolRegistry;

#[test]
fn finds_a_tool_by_its_exact_name() {
    let mut registry = ToolRegistry::new();
    registry.register(echo("echo"));
    registry.register(Box::new(FailingTool));
    assert_eq!(
        registry.get("echo").map(|t| t.name()),
        Some("echo")
    );
    assert_eq!(
        registry.get("fail").map(|t| t.name()),
        Some("fail")
    );
    assert!(registry.get("codegraph_echo").is_none());
    assert!(registry.get("").is_none());
}
