// codechi:test zit
use super::tool_registry_set_cli_index_gate_tests::gate_says;
use super::ToolRegistry;

#[test]
fn zut_cli_index_gate_is_none_until_one_is_set() {
    assert_eq!(gate_says(&ToolRegistry::new(), "blast"), None);
}
