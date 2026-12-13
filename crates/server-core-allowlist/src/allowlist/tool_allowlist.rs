//! One session's tool allowlist.

/// The allowlist a session lists and calls tools by: either the list its client named for it, its launcher's
/// raw `CCTING_MCP_TOOLS` (`told`), or, for a session no client named one for (a hello with no tools),
/// the serving process's own value (`untold`). A server shared by several clients has the environment of the
/// one that started it, which is why a client names its own. The two differ only in the text a refused call
/// gets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolAllowlist {
    /// Tool names as the list wrote them, or None for no allowlist: the default surface is listed and every
    /// registered tool may be called.
    pub names: Option<Vec<String>>,
    /// True when the session's client told it the list; false when it came from this process's environment.
    pub told: bool,
}
