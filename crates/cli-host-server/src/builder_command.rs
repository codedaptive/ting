//! `<program> builder`: the index builder process as a command of the one binary (SPEC item 9).

use ::cli_support_server::ServeEnv;
use ::ccsrv_daemon::state_dir;
use ::builder_process_host::run_builder;
use ::builder_process_host::BuilderProcessOptions;
use std::io::{Read, Write};

/// Runs the index builder of the state dir in `env` (`CCTING_STATE_DIR`, else `default_state_dir`, as `daemon`
/// finds it) on `stdin` and `stdout` (`run_builder`, with `BuilderProcessOptions::new`) and returns its exit code:
/// 0 once the server closes `stdin` (the builder stopped, or its exit grace ran out; see `run_builder`), 2 when
/// the builder cannot start. A state dir that cannot be named is `error: <why>` on `err` and 1, as the other
/// commands. The streams are owned and `'static` because `run_builder` reads `stdin` on a thread of its own.
/// Arguments after the command name are not taken: the server's `BuilderClient` starts the binary with `builder`
/// alone.
pub fn builder_command<R, W>(env: &ServeEnv, stdin: R, stdout: W, err: &mut dyn Write) -> i32
where
    R: Read + Send + 'static,
    W: Write + Send + 'static,
{
    match state_dir(&::server_host_proxy::daemon::TING, env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => run_builder(stdin, stdout, BuilderProcessOptions::new(dir)),
        Err(why) => {
            let _ = writeln!(err, "error: {why}");
            1
        }
    }
}
