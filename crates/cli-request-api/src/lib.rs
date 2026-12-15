//! Command and tool calls supplied by the program, independent of the transport.

mod control_failure;

pub use control_failure::ControlFailure;
use std::path::{Path, PathBuf};

/// Send a command to the server for a state directory.
pub type Command<R, A> = fn(&Path, &R) -> Result<A, ControlFailure>;

/// Services supplied by the program for commands that contact the machine server.
pub struct Server<R, A, T> {
    pub command: Command<R, A>,
    pub quiet: Command<R, A>,
    pub tool: fn(
        &Path, &str, serde_json::Map<String, serde_json::Value>, &Path, Option<&str>,
    ) -> Result<(T, PathBuf), ControlFailure>,
    pub rebuilding: fn(&Path, Option<&str>) -> bool,
}

/// Check refusal before server startup when a file occupies the state directory.
#[cfg(feature = "contracts")]
pub fn contract<R, A, T>(server: &Server<R, A, T>, request: &R, file: &Path) {
    assert!(file.is_file());
    for send in [server.command, server.quiet] {
        assert!(matches!(send(file, request), Err(ControlFailure::Failed(reason)) if !reason.is_empty()));
    }
    let answer = (server.tool)(file, "node", Default::default(), file, Some(".custom"));
    assert!(matches!(answer, Err(ControlFailure::Failed(reason)) if !reason.is_empty()));
    for folder in [None, Some(".custom")] {
        assert!(!(server.rebuilding)(file, folder));
    }
}
