//! The proxy an MCP host spawns (`serve --mcp`, spec item 2). The relay is ccsrvlib's (`ccsrv_relay`),
//! re-exported here; the functions below fill in Ting's identity, its client hello and its server command.

pub mod connect_with_hello;
pub use ccsrv_relay::*;
pub use connect_with_hello::connect_with_hello;

use crate::daemon::{ServerHello, ServerPaths, TING};
use crate::local_ipc::LocalStream;
use std::path::Path;
use std::time::Duration;

/// Connects to the Ting server on `socket` and sends `hello_line` if it runs `version`
/// (`ccsrv_relay::connect_with_hello_line`).
pub fn connect_with_hello_line(
    socket: &Path,
    version: &str,
    hello_timeout: Duration,
    hello_line: &str,
) -> ServerConnect {
    ccsrv_relay::connect_with_hello_line(&TING, socket, version, hello_timeout, hello_line)
}

/// The Ting server's hello on `stream` (`ccsrv_relay::read_server_hello`).
pub fn read_server_hello(stream: &mut LocalStream, timeout: Duration) -> Option<ServerHello> {
    ccsrv_relay::read_server_hello(&TING, stream, timeout)
}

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

/// Starts `<this program> serve --mcp` detached as the Ting server of `paths` (`ccsrv_relay::spawn_detached_server`).
pub fn spawn_detached_server(paths: &ServerPaths) -> std::io::Result<()> {
    ccsrv_relay::spawn_detached_server(&TING, paths, &["serve", "--mcp"])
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
