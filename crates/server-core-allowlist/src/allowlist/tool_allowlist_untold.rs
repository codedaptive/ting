//! `ToolAllowlist::untold`.

use super::{parse_tool_allowlist, ToolAllowlist};

impl ToolAllowlist {
    /// The list of a session its client told nothing: `process_value` is this process's own
    /// `CCTING_MCP_TOOLS` (None when unset).
    pub fn untold(process_value: Option<&str>) -> ToolAllowlist {
        ToolAllowlist {
            names: process_value.and_then(parse_tool_allowlist),
            told: false,
        }
    }
}
