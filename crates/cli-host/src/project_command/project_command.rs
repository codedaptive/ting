use super::parse_project_args::parse_project_args;
use super::project_args::ProjectArgs;
use super::run_project_list::run_project_list;
use super::run_project_register::run_project_register;
use super::run_project_remove::run_project_remove;
use ::cli_support::{Glyphs, ServeEnv};
use ::server_host::daemon::state_dir;
use std::io::Write;
use std::path::Path;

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
        ProjectArgs::Register => {
            let dir = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()).ok();
            run_project_register(dir.as_deref(), glyphs, out)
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
    match state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref()) {
        Ok(dir) => run(&dir, err),
        Err(why) => emit(err, &format!("error: {why}\n"), 1),
    }
}
