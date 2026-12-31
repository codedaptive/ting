// codechi:test zit
use super::tool_registry_register_cli_command_tests::{answer_of, Labelled};
use super::ToolRegistry;

#[test]
fn zut_cli_command_finds_a_command_by_its_exact_name() {
    let mut registry = ToolRegistry::new();
    registry.register_cli_command("callers", Box::new(Labelled("callers")));
    let rows = [("callers", Some("callers")), ("caller", None), ("Callers", None), ("", None)];
    for (name, expected) in rows {
        assert_eq!(answer_of(&registry, name).as_deref(), expected, "{name:?}");
    }
}
