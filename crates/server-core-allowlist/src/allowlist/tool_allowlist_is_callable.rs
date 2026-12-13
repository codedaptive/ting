//! `ToolAllowlist::is_callable`.

use super::ToolAllowlist;

impl ToolAllowlist {
    /// Whether a call of the tool named `name` may run. Not `is_listed`: with no allowlist every registered tool
    /// may be called, listed or not; with one, only the tools it names (a client that cached an older list is
    /// refused too).
    pub fn is_callable(&self, name: &str) -> bool {
        match &self.names {
            Some(names) => names.iter().any(|n| n == name),
            None => true,
        }
    }
}
