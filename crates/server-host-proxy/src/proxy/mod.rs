//! The proxy an MCP host spawns (`serve --mcp`, spec item 2). The relay is ccsrvlib's (`ccsrv_relay`),
//! the functions below fill in Ting's identity, and its client settings.

pub mod connect_with_hello;
pub use connect_with_hello::connect_with_hello;

use ccsrv_daemon::ServerPaths;
use crate::daemon::TING;
use ccsrv_relay::ReachFailure;
use crate::local_ipc::LocalStream;
use std::path::Path;

/// Finds or starts the Ting server of `state_dir` (`ccsrv_relay::reach_server`).
pub fn reach_server(
    state_dir: &Path,
    version: &str,
    hello_line: &str,
    replace_older: &dyn Fn(bool) -> bool,
    start: &dyn Fn(&ServerPaths) -> std::io::Result<()>,
) -> Result<LocalStream, ReachFailure> {
    let hello = client_settings(hello_line);
    ccsrv_relay::reach_server(&TING, state_dir, version, &hello, replace_older, start)
}

/// Capture client settings before crossing into a server shared by unrelated launchers.
fn client_settings(line: &str) -> String {
    let key = std::env::var("CODETEAM_SESSION").ok().filter(|s| !s.is_empty());
    let enabled = std::env::var("CCTING_TOKENS_SAVED").as_deref() == Ok("1");
    if key.is_none() && !enabled {
        return line.to_owned();
    }
    let Ok(mut hello) = serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(line) else {
        return line.to_owned();
    };
    if let Some(key) = key {
        hello.insert("session".into(), key.into());
    }
    if enabled {
        hello.insert("savingsLine".into(), true.into());
    }
    serde_json::Value::Object(hello).to_string()
}
