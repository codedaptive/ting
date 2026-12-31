//! Starts an isolated fixture group with a registry-owned Child, opted in to reaping once its leader exits.
use std::path::Path;
use std::process::Stdio;

use super::{clean_command, guard_spawn_reaped};

pub fn spawn_detached_reaped(
    root: &Path,
    program_and_args: &[&str],
    env: &[(String, String)],
) -> u32 {
    guard_spawn_reaped(
        root,
        clean_command(program_and_args[0], env)
            .args(&program_and_args[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )
    .expect("the fixture process starts with creation ownership")
    .0
}
