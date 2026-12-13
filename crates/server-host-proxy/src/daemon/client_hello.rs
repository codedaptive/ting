//! The line a launcher sends after it has checked the server's hello.

use serde::Serialize;

/// The client hello, shaped as the fork's `DaemonClientHello` with Ting's key `ccting_client` (spec rule 0):
/// the marker (1) that tells it from a JSON-RPC message, the launcher's pid and its host's (for the server's
/// dead-client sweep), the directory the session was launched in (fixes its repo anchor), its normalised
/// `--focus` directories and its raw `CCTING_MCP_TOOLS` (`""` when unset, so the session never inherits the
/// server process's own).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ClientHello {
    pub ccting_client: u32,
    pub pid: u32,
    #[serde(rename = "hostPid")]
    pub host_pid: Option<u32>,
    #[serde(rename = "launchDir", skip_serializing_if = "Option::is_none")]
    pub launch_dir: Option<String>,
    pub focus: Vec<String>,
    pub tools: String,
}
