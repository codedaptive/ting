// codechi:test zit
use super::{CliIndexGate, ToolRegistry};
use crate::projects::{open_fake_project, OpenProjects};
use std::path::Path;

/// Says every start is uncovered for its one tool.
pub(super) struct UncoveredFor(pub &'static str);

impl CliIndexGate for UncoveredFor {
    fn uncovered(&self, tool: &str, _: &Path, _: &Path, _: Option<&str>, _: &OpenProjects) -> bool {
        tool == self.0
    }
}

/// What the registry's gate says for `tool`, or None with no gate.
pub(super) fn gate_says(registry: &ToolRegistry, tool: &str) -> Option<bool> {
    let projects = OpenProjects::new(open_fake_project(), None);
    registry.cli_index_gate().map(|gate| gate.uncovered(tool, Path::new("/s"), Path::new("/r"), None, &projects))
}

#[test]
fn zut_set_cli_index_gate_sets_and_replaces_the_gate() {
    let mut registry = ToolRegistry::new();
    registry.set_cli_index_gate(Box::new(UncoveredFor("blast")));
    assert_eq!(gate_says(&registry, "blast"), Some(true));
    registry.set_cli_index_gate(Box::new(UncoveredFor("orphans")));
    assert_eq!(gate_says(&registry, "blast"), Some(false));
    assert_eq!(gate_says(&registry, "orphans"), Some(true));
}
