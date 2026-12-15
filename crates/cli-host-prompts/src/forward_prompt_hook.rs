//! `forward_prompt_hook`: the prompt hook after its arguments, answered by the machine server.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use cli_support_requests::{cli_data_folder, command_state_dir};
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use serde_json::json;

use super::prompt_hook_disabled::prompt_hook_disabled;

/// The hook after its arguments, with `env` looking up an environment variable by name. Switched off
/// (`prompt_hook_disabled`): 0 without reading `input`. Otherwise reads `input` to its end and has the machine
/// server of `env`'s state dir answer `prompt-hook` for it (`ask_cli_command_quietly`, which reaches or starts the
/// server without printing the launcher's notices), sending the payload as the request's `stdin`, `cwd` as where it
/// was launched and where its walk starts, the data folder `env` names (`cli_data_folder`; the hook probes, opens and
/// reads the rebuild lock of the indexes in that folder), the glyphs, and the home directory the hook refuses to scan (`HOME` when
/// non-empty, else the user's home). Only the answer's stdout, the injected context, is written, on `out`; the
/// answer's stderr (the rebuild warning) is dropped, as is everything else: the hook writes nothing on stderr. A bad
/// state dir, a server that cannot be reached or asked, or a failed write leaves nothing more written: the hook
/// never breaks the user's prompt, so it always returns 0 (server spec rule 44).
pub fn forward_prompt_hook(
    server: &cli_support_requests::Server,
    cwd: &Path,
    input: &mut dyn Read,
    env: &dyn Fn(&str) -> Option<String>,
    glyphs: &Glyphs,
    out: &mut dyn Write,
) -> i32 {
    if prompt_hook_disabled(env) {
        return 0;
    }
    // A read error keeps what arrived before it, as the fork's stream `error` handler does.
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
    // The state dir as every command reads it; its ignored-`CCTING_NO_DAEMON` line goes nowhere.
    let Ok(state) = command_state_dir(env, &mut std::io::sink()) else {
        return 0;
    };
    if let Ok(answer) = (server.quiet)(&state, &request) {
        // The prompt goes on whatever a failed write would say.
        let _ = out.write_all(answer.stdout.as_bytes());
    }
    0
}
