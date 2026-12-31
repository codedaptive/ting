// codechi:test zut
use super::MCP_TOOLS_ENV;

#[test]
fn names_the_ccting_variable() {
    assert_eq!(MCP_TOOLS_ENV, "CCTING_MCP_TOOLS");
}
