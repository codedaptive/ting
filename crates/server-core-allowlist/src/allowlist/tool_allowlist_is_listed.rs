//! `ToolAllowlist::is_listed`.

use super::{ToolAllowlist, DEFAULT_MCP_TOOLS};

impl tool_protocol::ToolListing for ToolAllowlist {
    /// Whether `tools/list` shows the tool named `name`: the allowlist names it, or, with no allowlist, it is on
    /// the default surface. An allowlist replaces the default surface entirely, so it can list any tool.
    fn is_listed(&self, name: &str) -> bool {
        match &self.names {
            Some(names) => names.iter().any(|n| n == name),
            None => DEFAULT_MCP_TOOLS.contains(&name),
        }
    }
}
