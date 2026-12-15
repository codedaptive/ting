//! Guard local commands against server access and model a server with no indexes.

use cli_request_api::{ControlFailure, Server};
use std::path::Path;

/// Reject every call from a command that should finish without contacting a server.
pub fn no_contact<R, A, T>() -> Server<R, A, T> {
    Server {
        command: |_, _| panic!("unexpected command"),
        quiet: |_, _| panic!("unexpected quiet command"),
        tool: |_, name, _, _, _| panic!("unexpected tool {name}"),
        rebuilding: |root, _| panic!("unexpected rebuild probe at {}", root.display()),
    }
}

/// Model a server with no indexes. A blocked state path prevents discovery.
pub fn empty<R, A, T>() -> Server<R, A, T> {
    Server {
        command: |state, _| Err(unavailable(state)),
        quiet: |state, _| Err(unavailable(state)),
        tool: |state, _, _, _, _| Err(unavailable(state)),
        rebuilding: |_, _| false,
    }
}

fn unavailable(state: &Path) -> ControlFailure {
    if state.is_file() {
        ControlFailure::Failed(format!("{} is a file", state.display()))
    } else {
        ControlFailure::NotInitialized
    }
}
