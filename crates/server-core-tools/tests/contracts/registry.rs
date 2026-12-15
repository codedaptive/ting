use project_fake::Table;
use server_core_tools::protocol::ToolRegistry;
use server_tool_fake::UncoveredAt;
use std::path::Path;

#[test]
fn empty() {
    for registry in [ToolRegistry::new(), ToolRegistry::default()] {
        assert!(registry.definitions().is_empty());
        assert!(registry.cli_command_names().is_empty());
        assert!(registry.get("unknown").is_none());
        assert!(registry.cli_command("unknown").is_none());
        assert!(registry.cli_index_gate().is_none());
    }
}

#[test]
fn gate_replacement() {
    let mut registry = ToolRegistry::new();
    let projects = Table::default();
    let root = Path::new("/repo");
    for expected in [true, false] {
        registry.set_cli_index_gate(Box::new(UncoveredAt(if expected { root.into() } else { "/other".into() }, None)));
        let gate = registry.cli_index_gate().unwrap();
        tool_protocol::contracts::cli_index_gate(gate, &projects, root, &[("explore", root, None, expected)]);
    }
}
