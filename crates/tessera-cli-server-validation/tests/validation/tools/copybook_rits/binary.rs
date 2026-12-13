use super::*;

/// The binary run with its own state dir; dropping it stops any server the run started under that dir.
struct Binary {
    state: PathBuf,
}

impl Binary {
    fn command(&self, cwd: &Path) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ccting-accept"));
        command
            .current_dir(cwd)
            .env("CCTING_STATE_DIR", &self.state)
            .env("CCTING_NO_WATCHDOG", "1")
            .env("CCTING_PPID_POLL_MS", "0")
            .env_remove("CCTING_NO_DAEMON")
            .env_remove(::server_core_allowlist::allowlist::MCP_TOOLS_ENV);
        command
    }
}

impl Drop for Binary {
    fn drop(&mut self) {
        let _ = self
            .command(std::env::temp_dir().as_path())
            .args(["daemon", "--stop"])
            .output();
    }
}

pub(super) fn context(repo: &IndexedRepo, query: &str) -> String {
    let binary = Binary {
        state: repo.root().join("state"),
    };
    let output = binary
        .command(repo.root())
        .arg("context")
        .arg(query)
        .arg("-p")
        .arg(repo.root())
        .args(["--format", "markdown"])
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}
