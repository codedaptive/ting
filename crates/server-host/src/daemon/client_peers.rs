use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClientPeers {
    pub pid: u32,
    pub host_pid: Option<u32>,
    pub launch_dir: Option<PathBuf>,
    pub focus: Option<Vec<String>>,
    pub session: Option<String>,
    pub tokens_saved: Option<String>,
    pub tools: Option<String>,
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
