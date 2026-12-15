//! What the server learns about one client from its hello.

use std::path::PathBuf;

/// One client's hello as the server keeps it (the fork's `ClientPeers`). `focus` and `tools` are None when
/// the hello did not carry them (or carried a shape the server drops), which is how a session never told an
/// allowlist (it reads the server process's own) differs from one told it has none (`tools: ""`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientPeers {
    pub pid: u32,
    pub host_pid: Option<u32>,
    /// The absolute launch directory; None without one, and the session then has no anchor.
    pub launch_dir: Option<PathBuf>,
    pub focus: Option<Vec<String>>,
    pub tools: Option<String>,
    /// Optional credit key captured when this client connected.
    pub session: Option<String>,
    /// The local client's explicit environment switch.
    pub savings_line: bool,
    /// True when the hello carried `control: 1` and no `launchDir` key at all: the ccting CLI's control
    /// connection, as the fork's daemon decides it, and the only connection `ccting/indexWrite` is answered on.
    pub control: bool,
}

impl ccsrv_daemon::ClientPids for ClientPeers {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn host_pid(&self) -> Option<u32> {
        self.host_pid
    }
}
