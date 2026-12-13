//! Runs `fixtures/snapshot_assoc_stop_runner.mjs` on copies of the real tool/stop_owned.mjs, tool/stop_budget.mjs and
//! bin/safe_path.mjs, beside a modelled tool/process_identity.mjs. The runner injects one failure at a numbered identity
//! question, or follows one scripted routing scenario, and intercepts every kill, so no pid is ever signalled.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::snapshot_diag_fields::{snippet, SECRET_TAIL};

/// A stop run: the stop's own failure line, exactly as written to stderr, and the runner's call and signal counts.
pub(super) struct StopRun {
    pub(super) stderr: String,
    facts: String,
}

impl StopRun {
    /// The text after `key=` on the runner's line for `key`, if it printed one.
    pub(super) fn fact(&self, key: &str) -> Option<&str> {
        let prefix = format!("{key}=");
        self.facts
            .lines()
            .find_map(|line| line.strip_prefix(prefix.as_str()))
    }
}

fn manifest(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/parity")
        .join(relative)
}

/// Copies the real stop files and the model into `root`, injects one failure at identity question `inject`, and runs
/// the stop to its failure line.
pub(super) fn run_stop(root: &Path, inject: Option<u32>) -> StopRun {
    let inject_arg = inject.map_or_else(|| "none".to_string(), |call| call.to_string());
    run_with(root, &inject_arg, "")
}

/// Runs the stop through one scripted routing scenario of the runner, with no injected failure.
pub(super) fn run_scenario(root: &Path, scenario: &str) -> StopRun {
    run_with(root, "none", scenario)
}

fn run_with(root: &Path, inject_arg: &str, scenario: &str) -> StopRun {
    for dir in ["tool", "bin", "state", "home"] {
        fs::create_dir_all(root.join(dir)).unwrap();
    }
    let copies = [
        ("tool/stop_owned.mjs", "tool/stop_owned.mjs"),
        ("tool/stop_budget.mjs", "tool/stop_budget.mjs"),
        ("bin/safe_path.mjs", "bin/safe_path.mjs"),
        (
            "cleanup/fixtures/snapshot_assoc_identity_model.mjs",
            "tool/process_identity.mjs",
        ),
    ];
    for (from, to) in copies {
        fs::copy(manifest(from), root.join(to)).unwrap();
    }
    let output = Command::new("node")
        .arg(manifest("cleanup/fixtures/snapshot_assoc_stop_runner.mjs"))
        .arg(root)
        .arg(inject_arg)
        .arg(scenario)
        .env("SNAP_ASSOC_SECRET_TAIL", SECRET_TAIL)
        .output()
        .unwrap_or_else(|error| panic!("could not start node for the stop runner: {error}"));
    let facts = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(
        facts.contains("identity_calls="),
        "the stop runner printed no call counts: {}",
        snippet(&facts)
    );
    let stderr = fs::read_to_string(root.join("stop_stderr.txt")).unwrap_or_else(|error| {
        panic!(
            "the stop wrote no failure line ({error}): {}",
            snippet(&facts)
        )
    });
    StopRun { stderr, facts }
}
