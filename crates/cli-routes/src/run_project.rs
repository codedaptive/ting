//! `run_project`: `<program> project` from the process's working directory and terminal.

use ::cli_host_project::project_command;
use cli_support_terminal::glyphs_for_terminal;
use cli_support_server::ServeEnv;
use std::path::{Path, PathBuf};

/// Runs `project_command` against the working directory. When that cannot be read the command still runs, with an
/// empty directory: help, a parse failure and `list` never use it, and an absolute path needs none, as in the fork,
/// whose `path.resolve` reads the working directory only for a relative path.
pub fn run_project(args: &[String], env: &ServeEnv) -> i32 {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::new());
    let cwd: &Path = &cwd;
    project_command(args, cwd, env, &glyphs_for_terminal(), &mut std::io::stdout(), &mut std::io::stderr())
}
