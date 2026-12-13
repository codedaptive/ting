//! Asking Jin which tests are registered on files.

use super::JinTest;
use serde_json::Value;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How long Ting waits for Jin before leaving its section out.
const JIN_WAIT: Duration = Duration::from_secs(5);

/// The tests Jin has registered on `files` (worktree-relative) at their current contents, from `<jin> tests-for
/// <files> --json` run in `root`, where `<jin>` is `CCTING_JIN` or `ccjin`. None when Jin is not installed, has no
/// records for this repository, answers in another form, or takes longer than 5 seconds: the blast radius is then
/// given without Jin's section.
pub fn jin_tests_for(root: &Path, files: &[String]) -> Option<Vec<JinTest>> {
    if files.is_empty() {
        return Some(Vec::new());
    }
    let program = std::env::var("CCTING_JIN").ok().filter(|p| !p.is_empty()).unwrap_or_else(|| "ccjin".into());
    let mut child = Command::new(program)
        .arg("tests-for")
        .args(files)
        .arg("--json")
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let started = Instant::now();
    while child.try_wait().ok()?.is_none() {
        if started.elapsed() > JIN_WAIT {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let output = child.wait_with_output().ok()?;
    if !output.status.success() {
        return None;
    }
    let answer: Value = serde_json::from_slice(&output.stdout).ok()?;
    if answer["version"] != 1 {
        return None;
    }
    let tests = answer["tests"].as_array()?;
    Some(
        tests
            .iter()
            .map(|t| JinTest {
                test: t["test"].as_str().unwrap_or("").to_string(),
                file: t["file"].as_str().unwrap_or("").to_string(),
                outcome: t["outcome"].as_str().unwrap_or("none").to_string(),
            })
            .collect(),
    )
}
