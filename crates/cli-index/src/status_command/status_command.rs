use super::parse_status_args::parse_status_args;
use super::render_not_initialized::render_not_initialized;
use ::cli_support::{ask_server_command, cli_data_folder, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use ::store::location::index_dir_in;
use ::server_core::deadline::STATUS_DEADLINE_ENV;
use std::io::Write;
use std::path::Path;

pub fn status_command(args: &[String], cwd: &Path, g: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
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
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(g)),
        env: std::env::var(STATUS_DEADLINE_ENV).ok()
            .map(|value| (STATUS_DEADLINE_ENV.to_string(), value)).into_iter().collect(),
        stdin: None,
    };
    let env = |name: &str| std::env::var(name).ok();
    let failure = match ask_server_command(&env, &request, out, err) {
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
