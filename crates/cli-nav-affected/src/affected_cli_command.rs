//! `AffectedCliCommand`: the `affected` command answered in the machine server (server spec rule 39).

use cli_nav_reach::affected_report;
use super::normalize_index_path::normalize_index_path;
use super::parse_affected_command::{parse_affected_command, FAILURE};
use cli_nav_support::nav_error;
use ::cli_support_terminal::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use std::io::Write;
use std::path::Path;

/// The `affected` command's `CliCommand`, registered under `affected`.
pub struct AffectedCliCommand(pub fn(&std::path::Path, Option<&str>) -> bool);

impl CliCommand for AffectedCliCommand {
    /// What `affected_command` prints for the request's words (`parse_affected_command`) and, under `--stdin`, the
    /// request's `stdin`: the changed files (the positional ones, then each trimmed non-empty line of `stdin`, all
    /// in the index's form relative to the call's `index_root`, blank ones dropped) go to `affected_report`,
    /// which opens that root in the request's data folder (`folder`, its raw `CCTING_DIR`) through the server's
    /// table. Its error is its diagnostic after the error glyph, exit 1;
    /// otherwise 0, also when no changed file is given. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_affected(self, call, &choice.glyphs(), &mut out, &mut err),
            Err(error) => nav_error(&ASCII_GLYPHS, &mut err, &format!("{FAILURE}: invalid glyphs: {error}")),
        };
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Parses the request's words, collects the changed files and prints the report; the exit status.
fn answer_affected(handler: &AffectedCliCommand, call: &CliCommandCall<'_>, glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let options = match parse_affected_command(&request.args, glyphs, out, err) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let stdin = request.stdin.as_deref().filter(|_| options.options.contains_key("--stdin")).unwrap_or("");
    let changed = changed_files(&options.positionals, stdin, &call.index_root);
    match affected_report(&changed, &options, glyphs, out, err, &|root| (handler.0)(root, request.folder.as_deref()), &|| {
        call.projects.open_in(&call.index_root, request.folder.as_deref())
    }) {
        Ok(()) => 0,
        Err(message) => nav_error(glyphs, err, &message),
    }
}

/// `positionals`, then each trimmed non-empty line of `stdin`, all normalized to the index's form under `root`
/// with the blank ones dropped.
fn changed_files(positionals: &[String], stdin: &str, root: &Path) -> Vec<String> {
    positionals
        .iter()
        .map(String::as_str)
        .chain(stdin.split('\n').map(str::trim).filter(|line| !line.is_empty()))
        .map(|file| normalize_index_path(file, root))
        .filter(|file| !file.is_empty())
        .collect()
}
