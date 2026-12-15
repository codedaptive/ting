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

/// Check port reuse, process output, failure diagnostics and an idle state directory.
#[cfg(feature = "contracts")]
pub fn contract(system: &dyn InstallSystem, state: &Path) {
    let file = state.join("port");
    let port = system.pick_http_port(&file).unwrap();
    assert_ne!(port, 0);
    assert_eq!(system.pick_http_port(&file).unwrap(), port);
    assert_eq!(system.stop_server(state), Ok(None));
    assert_eq!(system.run("echo", &["one", "two"]), Ok("one two\n".into()));
    assert!(system.run("false", &[]).unwrap_err().starts_with("false"));
}
