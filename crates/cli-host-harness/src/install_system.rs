//! `InstallSystem`: what install does outside the files it writes. It picks the server's HTTP port, stops a detached
//! server, and runs the service manager's commands (`launchctl`, `systemctl`). It is injected so tests bind no port,
//! stop no server and register no login service.

use std::path::Path;

pub trait InstallSystem {
    /// The port recorded in `port_file`, picking and recording a free one when none is.
    fn pick_http_port(&self, port_file: &Path) -> std::io::Result<u16>;
    /// Stops the server of `state_dir` when one answers its hello: Ok(Some(pid)) when it stopped one, Ok(None) when
    /// none ran, Err why it could not.
    fn stop_server(&self, state_dir: &Path) -> Result<Option<u32>, String>;
    /// Runs `program` with `args`, no shell; its stdout, or Err with why (spawn error, or non-zero exit and its
    /// stderr).
    fn run(&self, program: &str, args: &[&str]) -> Result<String, String>;
}
