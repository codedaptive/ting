//! `run_install`: `<program> install` and `<program> uninstall` from the process's environment and terminal.

use cli_host_install::{install_command, uninstall_command};
use cli_host_harness::InstallEnv;
use std::io::{IsTerminal, Write};

/// Runs `install_command` for `install`, else `uninstall_command`, on `out` and `err`, with the environment,
/// executable, working directory and terminal `InstallEnv::from_process` reads; `install` also reads its answers
/// from the process's stdin, `uninstall` asks nothing. An environment it cannot read is `error: <message>`
/// on `err` and exit 1, before anything is placed or removed.
pub fn run_install(install: Box<dyn cli_install_api::InstallSystem>, command: &str, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let env = match InstallEnv::from_process(
        &|name| std::env::var(name).ok(),
        std::env::current_exe().ok(),
        std::env::current_dir().ok(),
        std::io::stdin().is_terminal(),
        install,
    ) {
        Ok(env) => env,
        Err(message) => {
            let _ = writeln!(err, "error: {message}");
            return 1;
        }
    };
    if command == "install" {
        install_command(args, &env, &mut std::io::stdin().lock(), out, err)
    } else {
        uninstall_command(args, &env, out, err)
    }
}
