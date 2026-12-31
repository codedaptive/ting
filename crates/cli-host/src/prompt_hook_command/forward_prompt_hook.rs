use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ::cli_support::{cli_data_folder, command_state_dir, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use ::server_core::fault_log::FAULT_LOG_ENV;
use ::server_host::control::ask_cli_command_quietly;
use serde_json::json;

use super::prompt_hook_disabled::prompt_hook_disabled;

pub(super) fn forward_prompt_hook(
    cwd: &Path,
    input: &mut dyn Read,
    env: &dyn Fn(&str) -> Option<String>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> i32 {
    if prompt_hook_disabled(env) {
        return 0;
    }
    let mut raw = Vec::new();
    let _ = input.read_to_end(&mut raw);
    let home = env("HOME").filter(|home| !home.is_empty()).map(PathBuf::from).or_else(std::env::home_dir);
    let request = CliCommandRequest {
        command: "prompt-hook".to_string(),
        args: Vec::new(),
        launch_dir: cwd.to_path_buf(),
        start: cwd.to_path_buf(),
        start_is_root: false,
        folder: cli_data_folder(env),
        glyphs: json!(GlyphChoice::of(glyphs)),
        env: home.map(|home| ("HOME".to_string(), home.to_string_lossy().into_owned())).into_iter().collect(),
        stdin: Some(String::from_utf8_lossy(&raw).into_owned()),
    };
    let Ok(state) = command_state_dir(env, &mut std::io::sink()) else {
        return 0;
    };
    let faults = ::cli_support::process_fault_log(env(FAULT_LOG_ENV).as_deref(), &state);
    if let Ok(answer) = ask_cli_command_quietly(&state, faults.as_ref(), &request) {
        let _ = out.write_all(answer.stdout.as_bytes());
    }
    0
}
