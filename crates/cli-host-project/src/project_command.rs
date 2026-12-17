//! `project_command`: `<program> project` (fork `src/extensions/host/extension.ts:35-72` at `4fdda779`).

use cli_host_project_args::parse_project_args;
use cli_host_project_args::ProjectArgs;
use cli_host_registry::run_project_list;
use cli_host_registry::run_project_pin;
use cli_host_registry::run_project_register;
use cli_host_registry::run_project_remove;
use cli_host_registry::run_project_seed;
use cli_host_registry::run_project_unpin;
use cli_support_terminal::Glyphs;
use cli_support_server::ServeEnv;
use ::ccsrv_daemon::state_dir;
use std::io::Write;
use std::path::Path;

/// Runs `project list|seed|register|pin|unpin|remove` (`args` are the arguments after `project`; a path is resolved
/// against `cwd`) on the registry of the state dir in `env` (`CCTING_STATE_DIR`, else `$XDG_STATE_HOME/ccting`
/// when it is absolute, else `~/.local/state/ccting`) and returns the exit code; `seed` starts a builder as
/// `env.builder_program` when no server of that state dir routes it, and `register` goes through the machine
/// server's builder, reaching or starting the server. Help is printed on `out` with 0 and a parse
/// failure on `err` with 1, before the state dir is looked at; a state dir that cannot be named is `error: <why>` on
/// `err` and 1, as the other commands.
pub fn project_command(
    args: &[String],
    cwd: &Path,
    env: &ServeEnv,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match parse_project_args(args) {
        ProjectArgs::Help(text) => emit(out, &text, 0),
        ProjectArgs::Fail(text) => emit(err, &text, 1),
        ProjectArgs::List { json } => in_state_dir(env, err, |dir, _| run_project_list(dir, json, glyphs, out)),
        ProjectArgs::Seed(path) => in_state_dir(env, err, |dir, err| {
            run_project_seed(dir, cwd, &path, env.builder_program.as_deref(), glyphs, out, err)
        }),
        ProjectArgs::Register { folder, base, kind } => in_state_dir(env, err, |dir, err| {
            run_project_register(dir, cwd, &folder, &base, kind, glyphs, out, err)
        }),
        ProjectArgs::Pin(path) => in_state_dir(env, err, |dir, err| run_project_pin(dir, cwd, &path, glyphs, out, err)),
        ProjectArgs::Unpin(path) => {
            in_state_dir(env, err, |dir, err| run_project_unpin(dir, cwd, &path, glyphs, out, err))
        }
        ProjectArgs::Remove(path) => {
            in_state_dir(env, err, |dir, err| run_project_remove(dir, cwd, &path, glyphs, out, err))
        }
    }
}

fn emit(to: &mut dyn Write, text: &str, code: i32) -> i32 {
    let _ = to.write_all(text.as_bytes());
    code
}

/// `run` on the state dir `env` names, or `error: <why>` on `err` and 1 when it names none.
fn in_state_dir(env: &ServeEnv, err: &mut dyn Write, run: impl FnOnce(&Path, &mut dyn Write) -> i32) -> i32 {
    match state_dir(&::server_host_proxy::daemon::TING, env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => run(&dir, err),
        Err(why) => emit(err, &format!("error: {why}\n"), 1),
    }
}
