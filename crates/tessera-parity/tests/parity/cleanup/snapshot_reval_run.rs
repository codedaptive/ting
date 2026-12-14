//! Runs `fixtures/snapshot_reval_process_runner.mjs`: the real tool/process_snapshot.mjs against scripted ps rows, scripted
//! liveness probes and a scripted budget. The runner prints result kinds, provenance booleans, call counts, the ordered
//! call sequence and the safe annotation; a test reads those, never a row, an identity value or a secret.
use std::path::Path;
use std::process::Command;

/// A synthetic secret in the scripted rows' environment. The runner never prints it, so a test checks that it is absent.
pub(super) const SECRET: &str = "SNAPREVAL-SECRET-TAIL-4e7a";

/// One scripted case's printed facts, one `key=value` line each.
pub(super) struct RevalRun {
    stdout: String,
}

impl RevalRun {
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

    pub(super) fn text(&self) -> &str {
        &self.stdout
    }
}

/// Runs one named case of the revalidation runner in its own node process.
pub(super) fn run_case(case: &str) -> RevalRun {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/parity");
    let dir = crate::test_dir::TestDir::new("snapshot");
    let tool = crate::cleanup::install_stop::install_stop(&dir.path);
    let output = Command::new("node")
        .arg(tests.join("cleanup/fixtures/snapshot_reval_process_runner.mjs"))
        .arg(tool.join("process_snapshot.mjs"))
        .arg(case)
        .env("SNAP_REVAL_SECRET", SECRET)
        .output()
        .unwrap_or_else(|error| panic!("could not start node for {case}: {error}"));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        output.status.success() && stdout.contains("sequence="),
        "the revalidation runner did not finish case {case}: {}",
        String::from_utf8_lossy(&output.stderr)
            .replace(SECRET, "<secret>")
            .chars()
            .take(300)
            .collect::<String>()
    );
    RevalRun { stdout }
}
