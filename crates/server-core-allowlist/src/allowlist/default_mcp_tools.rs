//! The tools `tools/list` shows when a session has no allowlist.

/// Tool names of the default surface: `explore` alone, as the fork's `DEFAULT_MCP_TOOLS`. Explore returns the
/// source of the relevant symbols in one call; the narrower tools are each a slice of it, and their mere presence
/// steers agents to the wrong one, so they are callable but not listed until `CCTING_MCP_TOOLS` names them.
pub const DEFAULT_MCP_TOOLS: [&str; 1] = ["explore"];
