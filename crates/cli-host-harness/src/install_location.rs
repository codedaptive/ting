//! `InstallLocation`: whether Claude's skill and MCP entry go in the home directory or the current project.

/// `Global` (the default) writes under the home directory; `Local` writes Claude's skill and MCP config in the
/// current directory (`.claude/skills/`, `.mcp.json`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallLocation {
    Global,
    Local,
}
