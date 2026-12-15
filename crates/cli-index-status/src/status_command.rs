//! `status_command`: the fork's `status [path]` command (codegraph.ts:1198-1487 at `4fdda779`), without its
//! `--strict`, asked of the machine server.

use super::parse_status_args::parse_status_args;
use cli_index_report::render_not_initialized;
use cli_support_requests::ask_server_command;
use cli_support_requests::cli_data_folder;
use server_host_exchange::ControlFailure;
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use ::shared_paths::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store_location::index_dir_in;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

/// Runs `status` from `cwd`: help (`-h`/`--help` before `--`) on `out`; a parse error on `err` with exit 1. Otherwise
/// the machine server answers (`StatusCliCommand`, server spec rule 39): the CLI sends the `[path]` operand resolved
/// against `cwd` as the start, the server reports on the nearest initialized index at or above it, as text or with
/// `-j` one JSON line, and the CLI prints what the server answers with its exit code. When the server finds no
/// initialized index (during a first build the server answers the building note instead, exit 0), the CLI prints the not-initialized answer for the start, naming the data folder its own
/// `CCTING_DIR` gives (`cli_data_folder`, the folder the request names), exit 0; the CLI itself never opens or
/// probes the index. A failure to reach or ask the server, or to write the report, is the fork's red
/// `Failed to get status: <message>` on `err`, exit 1.
pub fn status_command(server: &cli_support_requests::Server, args: &[String], cwd: &Path, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    if args.iter().take_while(|a| a.as_str() != "--").any(|a| a == "--help" || a == "-h") {
        let help = format!(
            "Usage: {PROGRAM_NAME} status [options] [path]\n\nShow index status and statistics\n\nOptions:\n  \
             -j, --json  Output as JSON\n  -h, --help  display help for command\n"
        );
        return i32::from(write!(out, "{help}").is_err());
    }
    let parsed = match parse_status_args(args) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        },
    };
    let start = resolve_path(cwd, Path::new(parsed.path.as_deref().filter(|p| !p.is_empty()).unwrap_or(".")));
    let request = CliCommandRequest {
        command: "status".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: start.clone(),
        start_is_root: false,
        // ask_server_command sends the folder the CLI's environment names.
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(g)),
        env: BTreeMap::new(),
        stdin: None,
    };
    let env = |name: &str| std::env::var(name).ok();
    let failure = match ask_server_command(server, &env, &request, out, err) {
        Ok(code) => return code,
        Err(ControlFailure::NotInitialized) => {
            match render_not_initialized(&start, &index_dir_in(&start, cli_data_folder(&env).as_deref()), parsed.json, g, out) {
                Ok(()) => return 0,
                Err(error) => error.to_string(),
            }
        },
        Err(ControlFailure::Failed(why)) => why,
    };
    let _ = writeln!(err, "{} Failed to get status: {failure}", g.colors.paint(g.colors.red, g.err));
    1
}
