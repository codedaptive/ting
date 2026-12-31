use super::grep_options::GREP_OPTIONS;
use super::grep_usage::grep_usage;
use super::parse_grep_args::parse_grep_args;
use crate::tool_forms::command_help;
use ::cli_support::{ask_server_command, ControlFailure, GlyphChoice, Glyphs};
use ::server_core::protocol::CliCommandRequest;
use ::shared::git::resolve_path;
use ::shared::PROGRAM_NAME;
use std::io::Write;
use std::path::Path;

pub fn grep_command(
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
    match ask_server_command(&|name| std::env::var(name).ok(), &request, out, err) {
        Ok(code) => code,
        Err(ControlFailure::NotInitialized | ControlFailure::NotInitializedWithUnreadLineage) => no_index(err),
        Err(ControlFailure::Failed(why)) => {
            let _ = writeln!(err, "✗ {why}");
            1
        }
    }
}
