//! Starts an isolated fixture group with a creation-owned Child retained under its sandbox before returning its PID.
use std::path::Path;
use std::process::Stdio;

use super::{clean_command, guard_spawn};

pub fn spawn_detached(root: &Path, program_and_args: &[&str], env: &[(String, String)]) -> u32 {
    guard_spawn(
        root,
        clean_command(program_and_args[0], env)
            .args(&program_and_args[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the fixture process starts with creation ownership")
}
