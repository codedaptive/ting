use super::*;

/// One `serve --mcp` process: its stdin, and its stdout lines as they arrive.
pub(super) struct Launcher {
    pub(super) child: ManagedChild,
    stdin: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Launcher {
    pub(super) fn start(fixture: &Fixture, extra: &[(&str, &str)]) -> Launcher {
        Self::start_inner(fixture, extra, false)
    }

    pub(super) fn start_inner(fixture: &Fixture, extra: &[(&str, &str)], capture_stderr: bool) -> Launcher {
        let mut child = ManagedChild(Command::new(env!("CARGO_BIN_EXE_ccting-accept"))
            .args(["serve", "--mcp"])
            .current_dir(fixture.repo())
            .env("CCTING_STATE_DIR", fixture.state())
            .env_remove("CCTING_NO_DAEMON")
            .env_remove("CCTING_MCP_TOOLS")
            .envs(extra.iter().copied())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if capture_stderr { Stdio::piped() } else { Stdio::null() })
            .spawn()
            .expect("spawn ccting"));
        let stdout = child.0.stdout.take().unwrap();
        let (tx, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = tx.send(line);
            }
        });
        let stdin = child.0.stdin.take();
        Launcher {
            child,
            stdin,
            lines,
        }
    }

    pub(super) fn request(&mut self, id: u64, method: &str, params: Value) -> Value {
        let line = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{line}").unwrap();
        let reply = self.lines.recv_timeout(HANG_GUARD).expect("a reply");
        let reply: Value = serde_json::from_str(&reply).unwrap();
        assert_eq!(reply["id"], json!(id), "{reply}");
        reply
    }

    pub(super) fn finish_with_stderr(mut self) -> (i32, String) {
        drop(self.stdin.take());
        let code = self.exit_code();
        let mut stderr = String::new();
        self.child.0.stderr.take().unwrap().read_to_string(&mut stderr).unwrap();
        (code, stderr)
    }

    /// Closes stdin, as a host that exits does, and returns the exit code.
    pub(super) fn finish(mut self) -> i32 {
        drop(self.stdin.take());
        self.exit_code()
    }

    fn exit_code(&mut self) -> i32 {
        self.child.wait_for_exit(HANG_GUARD).expect("launcher failed to exit").code().unwrap_or(-1)
    }
}
