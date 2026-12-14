//! Runs `fixtures/snapshot_assoc_process_runner.mjs`: the real tool/process_snapshot.mjs against mocked OS calls, a
//! virtual clock and a scripted budget. The runner prints only the safe annotation, the label of the Error that escaped,
//! call counts and the ordered call sequence; a test reads those, never an Error message.
use std::path::Path;
use std::process::Command;

use super::snapshot_diag_fields::{snippet, SECRET_STDERR, SECRET_TAIL};

/// One scripted case's printed facts, one `key=value` line each.
pub(super) struct AssocRun {
    stdout: String,
}

impl AssocRun {
    /// The text after `key=` on the line that starts with it, if the runner printed that line.
    pub(super) fn get(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.stdout
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }

    pub(super) fn annotation(&self) -> &str {
        self.get("annotation").unwrap_or("")
    }
}

/// Runs one named case of the process runner in its own node process.
pub(super) fn run_case(case: &str) -> AssocRun {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let dir = crate::test_dir::TestDir::new("snapshot");
    let tool = crate::cleanup::install_stop::install_stop(&dir.path);
    let output = Command::new("node")
        .arg(tests.join("cleanup/fixtures/snapshot_assoc_process_runner.mjs"))
        .arg(tool.join("process_snapshot.mjs"))
        .arg(case)
        .env("SNAP_ASSOC_SECRET_TAIL", SECRET_TAIL)
        .env("SNAP_ASSOC_SECRET_STDERR", SECRET_STDERR)
        .output()
        .unwrap_or_else(|error| panic!("could not start node for {case}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("sequence="),
        "the process runner did not finish case {case}: {}",
        snippet(&String::from_utf8_lossy(&output.stderr))
    );
    AssocRun { stdout }
}
