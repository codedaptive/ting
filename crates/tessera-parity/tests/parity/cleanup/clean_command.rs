//! A command whose environment is exactly the given variables, so the developer's shell (make variables, PARITY_* and
//! CORPUS_* settings) never reaches a harness run.
use std::process::Command;

pub fn clean_command(program: &str, env: &[(String, String)]) -> Command {
    let mut cmd = Command::new(program);
    cmd.env_clear();
    for (key, value) in env {
        cmd.env(key, value);
    }
    cmd
}
