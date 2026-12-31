// codechi:test zut
use super::DEFAULT_MCP_TOOLS;

#[test]
fn the_default_surface_is_explore_alone() {
    assert_eq!(DEFAULT_MCP_TOOLS, ["explore"]);
}
