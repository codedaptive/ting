//! `service_env`: the environment the login service runs the server with.

use ::server_core_wire::serve_env::DAEMON_INTERNAL_ENV;
use std::path::Path;

/// The daemon-internal flag, so `serve --mcp` runs the server itself rather than a proxy to one, and the state dir,
/// pinned: the service must serve the state dir install recorded the port in, whatever `XDG_STATE_HOME` the login
/// session has, and a service that resolved its own state dir could serve another one. No host PPID is set: the
/// service's server has no host to outlive.
pub(crate) fn service_env(state_dir: &Path) -> Vec<(String, String)> {
    vec![
        (DAEMON_INTERNAL_ENV.to_owned(), "1".to_owned()),
        ("CCTING_STATE_DIR".to_owned(), state_dir.display().to_string()),
    ]
}
