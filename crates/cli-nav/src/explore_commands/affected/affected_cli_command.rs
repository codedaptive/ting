//! `AffectedCliCommand`: the `affected` command answered in the machine server (server spec rule 39).

use super::affected_asks_for_json::affected_asks_for_json;
use super::affected_report::affected_report;
use super::normalize_index_path::normalize_index_path;
use super::parse_affected_command::{parse_affected_command, FAILURE};
use crate::nav_commands::support::nav_error;
use ::cli_support::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::io::Write;
use std::path::Path;

/// The `affected` command's `CliCommand`, registered under `affected`.
pub struct AffectedCliCommand;

impl CliCommand for AffectedCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        affected_asks_for_json(&request.args)
    }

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
            Ok(choice) => answer_affected(call, &choice.glyphs(), &mut out, &mut err),
            Err(error) => nav_error(&ASCII_GLYPHS, &mut err, &format!("{FAILURE}: invalid glyphs: {error}")),
        };
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

fn answer_affected(call: &CliCommandCall<'_>, glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let options = match parse_affected_command(&request.args, glyphs, out, err) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let stdin = request.stdin.as_deref().filter(|_| options.options.contains_key("--stdin")).unwrap_or("");
    let changed = changed_files(&options.positionals, stdin, &call.index_root);
    match affected_report(&changed, &options, glyphs, out, err, call.rebuild_in_progress, &|| {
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
