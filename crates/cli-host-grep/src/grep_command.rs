use super::grep_options::GREP_OPTIONS;
use super::grep_usage::grep_usage;
use cli_host_patterns::parse_grep_args;
use cli_host_forms::command_help;
use cli_support_requests::ask_server_command;
use server_host_exchange::ControlFailure;
use cli_support_terminal::{GlyphChoice, Glyphs};
use ::tool_protocol::CliCommandRequest;
use ::shared_paths::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

pub fn grep_command(
    server: &cli_support_requests::Server,
    args: &[String],
    cwd: &Path,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let parsed = match parse_grep_args(args) {
        Ok(Some(parsed)) => parsed,
        Ok(None) => return command_help("grep", &GREP_OPTIONS, out, err),
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return 1;
        }
    };
    let explicit = parsed.project_path.as_deref().map(|path| resolve_path(cwd, Path::new(path)));
    let no_index = |err: &mut dyn Write| {
        let _ = match &explicit {
            Some(root) => writeln!(err, "✗ no Ting index at {} — run {PROGRAM_NAME} init there first", root.display()),
            None => writeln!(
                err,
                "✗ no Ting index at or above {} — run {PROGRAM_NAME} init in the project first",
                cwd.display()
            ),
        };
        1
    };
    let request = CliCommandRequest {
        command: "grep".to_string(),
        args: args.to_vec(),
        launch_dir: cwd.to_path_buf(),
        start: explicit.clone().unwrap_or_else(|| cwd.to_path_buf()),
        start_is_root: explicit.is_some(),
        folder: None,
        glyphs: serde_json::json!(GlyphChoice::of(glyphs)),
        env: Default::default(),
        stdin: None,
    };
    match ask_server_command(server, &|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized) => no_index(err),
        Err(ControlFailure::Failed(why)) => {
            let _ = writeln!(err, "✗ {why}");
            1
        }
    }
}
