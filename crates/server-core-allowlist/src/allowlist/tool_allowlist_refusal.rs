//! `ToolAllowlist::refusal`.

use super::ToolAllowlist;

impl ToolAllowlist {
    /// The error text of a call `is_callable` refuses, as the fork's `errorResult` spells it: a session told its
    /// list names that list, an untold one names this process's variable.
    pub fn refusal(&self, name: &str) -> String {
        if self.told {
            format!("Error: Tool {name} is not enabled for this session (CCTING_MCP_TOOLS)")
        } else {
            format!("Error: Tool {name} is disabled via CCTING_MCP_TOOLS")
        }
    }
}
