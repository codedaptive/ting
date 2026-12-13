//! The refusal of a Ting server of another version.

/// The error botLink reports (exit 1) when the server at `endpoint` runs version `theirs` rather than this
/// release's `version`. Two places use it: `connect_bot_transport` for a given socket's hello version
/// and `connect_http_transport` for the HTTP `initialize` reply's `serverInfo.version`; each must be exactly this
/// release.
pub fn other_version_refusal(endpoint: &str, theirs: &str, version: &str) -> String {
    format!("the Ting server on {endpoint} runs version {theirs}, not {version}")
}
