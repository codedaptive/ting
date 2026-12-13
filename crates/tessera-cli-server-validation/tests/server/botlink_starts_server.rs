//! Botlink starts the detached machine server when a ping has no server to reach.

use crate::fixture::{init_repo, TempDir};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// The machine server botlink started for `state`, stopped with `daemon --stop` from `repo` on drop.
pub struct StopServer {
    pub repo: PathBuf,
    pub state: PathBuf,
}

impl StopServer {
    fn stop(&self) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(["daemon", "--stop"])
            .current_dir(&self.repo)
            .env("CCTING_STATE_DIR", &self.state)
            .env_remove("CCTING_MCP_TOOLS")
            .stdin(Stdio::null())
            .output()
            .expect("run daemon --stop")
    }
}

impl Drop for StopServer {
    fn drop(&mut self) {
        let _ = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(["daemon", "--stop"])
            .current_dir(&self.repo)
            .env("CCTING_STATE_DIR", &self.state)
            .env_remove("CCTING_MCP_TOOLS")
            .stdin(Stdio::null())
            .output();
    }
}

pub(crate) fn zit_botlink_starts_server_for_ping() {
    for (transport, args) in [
        ("socket", &["botlink", "ping"][..]),
        ("http", &["botlink", "ping", "--http"][..]),
    ] {
        let tmp = TempDir::new(transport);
        let repo = init_repo(&tmp.path.join("repo"));
        let state = tmp.path.join("state");
        assert!(!state.exists(), "{transport}: no server before ping");
        let server = StopServer { repo, state };
        let out = Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(args)
            .current_dir(&server.repo)
            .env("CCTING_STATE_DIR", &server.state)
            .env_remove("CCTING_MCP_TOOLS")
            .stdin(Stdio::null())
            .output()
            .expect("run botlink ping");
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(text.matches('\n').count(), 1, "{transport}: {text}");
        let response: Value = serde_json::from_str(text.trim_end()).expect("stdout is JSON");
        assert_eq!(out.status.code(), Some(0), "{transport}: {response}");
        assert_eq!(response["ok"], json!(true), "{transport}: {response}");
        assert_eq!(response["transport"], json!(transport));
        assert_eq!(response["build"], json!(env!("CARGO_PKG_VERSION")));
        if transport == "http" {
            let port = std::fs::read_to_string(server.state.join("http-port")).unwrap();
            assert_eq!(
                response["endpoint"],
                json!(format!("http://127.0.0.1:{}/mcp", port.trim()))
            );
        }
        let stopped = server.stop();
        assert_eq!(
            stopped.status.code(),
            Some(0),
            "{transport}: {}",
            String::from_utf8_lossy(&stopped.stderr)
        );
        assert!(!server.state.join("server.pid").exists(), "{transport}");
    }
}
