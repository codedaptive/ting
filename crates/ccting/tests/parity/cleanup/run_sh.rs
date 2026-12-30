//! Runs a script with `sh` from the test's own working directory in a clean environment and
//! captures what it printed and how it ended.
use std::path::Path;

use super::run_sh_in::run_sh_in;
use super::sh_run::ShRun;

pub fn run_sh(script: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    run_sh_in(script, args, env, Path::new("."))
}
