//! Which `serve --mcp` this process is.

/// How `serve --mcp` runs, decided from the environment (`ServeEnv::from_process`): the detached machine server
/// itself, or the proxy a host launches (the usual case).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServeMode {
    /// Find or start the machine server and proxy the session to it.
    #[default]
    Proxy,
    /// Be the machine server (`CCTING_DAEMON_INTERNAL`, set on the process the proxy starts).
    Server,
}
