use super::nav_command_form;
use super::support::{nav_error, not_initialized_text};
use ::cli_support::{ask_server_command, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

pub(in crate::nav_commands) fn ask_nav_server(
    command: &str,
    args: &[String],
    start: &Path,
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let env = |name: &str| std::env::var(name).ok();
    let request = CliCommandRequest {
        command: command.to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.to_path_buf(),
        start_is_root: false,
        folder: None,
        glyphs: serde_json::to_value(GlyphChoice::of(glyphs)).unwrap_or_default(),
        env: match command {
            "query" | "callers" | "node" => {
                let home = ::shared::sensitive_path::real_home();
                ::cli_support::savings_request_env(&env, home.as_deref(), err)
            }
            _ => BTreeMap::new(),
        },
        stdin: None,
    };
    match ask_server_command(&env, &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => nav_error(glyphs, err, &not_initialized_text(command, start)),
        Err(ControlFailure::Failed(why)) => {
            let failure = nav_command_form(command).map_or("", |(_, _, failure)| failure);
            nav_error(glyphs, err, &format!("{failure}: {why}"))
        }
    }
}
