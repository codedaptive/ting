use super::affected_asks_for_json::affected_asks_for_json;
use super::affected_report::affected_report;
use super::normalize_index_path::normalize_index_path;
use super::parse_affected_command::{parse_affected_command, FAILURE};
use crate::nav_commands::support::nav_error;
use ::cli_support::{Answered, GlyphChoice, Glyphs, ASCII_GLYPHS};
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall, CliCommandRequest};
use std::io::Write;
use std::path::Path;

pub struct AffectedCliCommand;

impl CliCommand for AffectedCliCommand {
    fn asks_for_json(&self, request: &CliCommandRequest) -> bool {
        affected_asks_for_json(&request.args)
    }

    fn gives_completeness(&self, _request: &CliCommandRequest) -> bool {
        true
    }

    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let request = call.request;
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let answered = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
            Ok(choice) => answer_affected(call, &choice.glyphs(), &mut out, &mut err),
            Err(error) => nav_error(&ASCII_GLYPHS, &mut err, &format!("{FAILURE}: invalid glyphs: {error}")).into(),
        };
        answered.into_cli_answer(&out, &err)
    }
}

fn answer_affected(call: &CliCommandCall<'_>, glyphs: &Glyphs, out: &mut dyn Write, err: &mut dyn Write) -> Answered {
    let request = call.request;
    let options = match parse_affected_command(&request.args, glyphs, out, err) {
        Ok(options) => options,
        Err(code) => return code.into(),
    };
    let stdin = request.stdin.as_deref().filter(|_| options.options.contains_key("--stdin")).unwrap_or("");
    let changed = changed_files(&options.positionals, stdin, &call.index_root);
    match affected_report(&changed, &options, glyphs, out, err, call.rebuild_in_progress, &|| {
        call.projects.open_in(&call.index_root, request.folder.as_deref())
    }) {
        Ok(answered) => answered,
        Err(message) => nav_error(glyphs, err, &message).into(),
    }
}

fn changed_files(positionals: &[String], stdin: &str, root: &Path) -> Vec<String> {
    positionals
        .iter()
        .map(String::as_str)
        .chain(stdin.split('\n').map(str::trim).filter(|line| !line.is_empty()))
        .map(|file| normalize_index_path(file, root))
        .filter(|file| !file.is_empty())
        .collect()
}
