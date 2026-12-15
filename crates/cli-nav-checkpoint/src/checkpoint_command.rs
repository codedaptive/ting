//! `checkpoint_command`: `checkpoint [path] [--fresh] [-j, --json]` (fork 4fdda779 cli.ts:318-352,
//! runCheckpointCommand; cli.ts:102-132 freshBeforeAnswer), asked of the machine server.

use super::checkpoint_help::checkpoint_help;
use super::failed::failed;
use super::parse_checkpoint_args::parse_checkpoint_args;
use cli_support_requests::ask_server_command;
use server_host_exchange::ControlFailure;
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use ::shared_paths::resolve_path;
use std::io::Write;
use std::path::Path;

/// The environment the server-side answer (`CheckpointCliCommand`) reads from the request: the `--fresh` bound and
/// the settle wait's cap.
const ENV: &[&str] = &["CCTING_FRESH_TIMEOUT_MS", "CCTING_FRESH_SETTLE_TIMEOUT_MS"];

/// Parses `args` (argument errors and help are answered here) and has the machine server answer the rest
/// (`CheckpointCliCommand`, server spec rule 39): the CLI sends the `[path]` operand resolved against `cwd` as
/// the start, the server answers from the nearest initialized index at or above it, and the CLI prints what the
/// server answers. The answer is the checkpoint of that index: text, or one JSON line with `-j`; `--fresh` first has the server's
/// index builder hold the root and sync it until nothing is pending or CCTING_FRESH_TIMEOUT_MS passes, and a `--fresh` that ends
/// not fresh says why (the text's `Note:` line, on `err` with `-j`). A sync still running at that bound is waited
/// for after the checkpoint, up to CCTING_FRESH_SETTLE_TIMEOUT_MS, before the answer comes; past it, a line on
/// `err` says the sync keeps running in the server's index builder. Exit 0 fresh, 3 not fresh, 1 on an argument
/// error, an uninitialized project (the server finds no initialized index at or above the start; during a first build it
/// answers the building note instead, exit 0) or a failure; help
/// is 0. Error lines carry the error glyph uncoloured, as the fork's extension commands print them.
pub fn checkpoint_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_checkpoint_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    if parsed.help {
        return match write!(out, "{}", checkpoint_help()) {
            Ok(()) => 0,
            Err(error) => failed(glyphs, err, &error.to_string()),
        };
    }
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().filter(|p| !p.is_empty()).unwrap_or(".")));
    let not_initialized = |err: &mut dyn Write| {
        let _ = writeln!(err, "{} Ting not initialized in {}", glyphs.err, start.display());
        1
    };
    let request = CliCommandRequest {
        command: "checkpoint".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.clone(),
        start_is_root: false,
        // ask_server_command sends the folder the CLI's environment names.
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        env: ENV.iter().filter_map(|name| Some(((*name).to_string(), std::env::var(name).ok()?))).collect(),
        stdin: None,
    };
    match ask_server_command(server, &|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => not_initialized(err),
        Err(ControlFailure::Failed(why)) => failed(glyphs, err, &why),
    }
}
