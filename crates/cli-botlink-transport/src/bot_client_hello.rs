//! The client hello botlink sends the machine server.

use ::cli_support_server::ServeEnv;
use ::server_host_proxy::daemon::ClientHello;
use std::path::Path;

/// The hello that makes a botlink session any MCP client's: this process's pid and no host pid, `launch_dir` as
/// its repo anchor (so `projectPath` must lie inside it, as for every session), no focus, and this process's
/// `CCTING_MCP_TOOLS` (`env.tools`, empty when unset) as its tool allowlist.
pub fn bot_client_hello(env: &ServeEnv, launch_dir: &Path) -> ClientHello {
    ClientHello {
        ccting_client: 1,
        pid: std::process::id(),
        host_pid: None,
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: Vec::new(),
        tools: env.tools.clone().unwrap_or_default(),
    }
}
