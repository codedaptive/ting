//! `ToolAllowlist::told`.

use super::{parse_tool_allowlist, ToolAllowlist};

impl ToolAllowlist {
    /// The list a client named for its session: its launcher's raw `CCTING_MCP_TOOLS`, `""` when unset there.
    /// A blank value is "told: no allowlist", so a client without one never inherits the serving process's.
    pub fn told(raw: &str) -> ToolAllowlist {
        ToolAllowlist {
            names: parse_tool_allowlist(raw),
            told: true,
        }
    }
}
