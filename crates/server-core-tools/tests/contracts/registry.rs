use project_fake::Table;
use server_core_tools::protocol::ToolRegistry;
use tool_protocol::{CliIndexGate, Projects};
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

struct Gate(bool);

impl CliIndexGate for Gate {
    fn uncovered(&self, _: &str, _: &Path, _: &Path, _: Option<&str>, _: &dyn Projects) -> bool {
        self.0
    }
}

#[test]
fn gate_replacement() {
    let mut registry = ToolRegistry::new();
    let projects = Table::default();
    let root = Path::new("/repo");
    for expected in [true, false] {
        registry.set_cli_index_gate(Box::new(Gate(expected)));
        let gate = registry.cli_index_gate().unwrap();
        tool_protocol::contracts::cli_index_gate(gate, &projects, root, &[("blast", root, None, expected)]);
    }
}
