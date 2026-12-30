//! Whether `tools/list` names one spec tool.

/// True when `listed` names `mcp_name` (`symbol`) exactly; a prefixed name (`codegraph_symbol`) is not it.
pub fn tool_listed(listed: &[String], mcp_name: &str) -> bool {
    listed.iter().any(|name| name == mcp_name)
}
