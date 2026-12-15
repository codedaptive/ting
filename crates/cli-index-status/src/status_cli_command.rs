//! `StatusCliCommand`: the `status` command answered in the machine server (server spec rule 39).

use super::parse_status_args::parse_status_args;
use cli_index_report::render_status_json;
use cli_index_report::render_status_text;
use cli_index_report::StatusFacts;
use ::cli_support_terminal::{GlyphChoice, Glyphs, ASCII_GLYPHS};
use graph_data::WorktreeIndexMismatch;
use ::tool_protocol::ProjectHandle;
use ::tool_protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use graph_data::StateRead;
use ::tool_support_state::{unsettled_json, unsettled_text};
use std::io::{self, Write};
use std::path::Path;

/// The `status` command's `CliCommand`, registered under `status`.
pub struct StatusCliCommand {
    pub mismatch: fn(&Path, &Path) -> Option<WorktreeIndexMismatch>,
    pub read: fn(
        &dyn ProjectHandle, &Path, Option<&str>, Option<WorktreeIndexMismatch>,
    ) -> Result<StateRead<StatusFacts>, String>,
}

impl CliCommand for StatusCliCommand {
    /// What `status_command` prints for the request's words, computed on the index at the call's `index_root` (the
    /// nearest initialized ancestor of the request's start, which the server picked) in the data folder the request
    /// names (`folder`, server spec rule 39), opened through the server's table: the statistics as text, or with `-j`
    /// one JSON line, naming the index state they were read from, exit 0; when the index changed during every try, the
    /// unsettled answer (`unsettled_text`, `unsettled_json`). The worktree mismatch is judged from the request's
    /// start; `indexPath` is the request's data folder under the root (`index_dir_in`), the folder it read.
    /// A parse error is its message on stderr, exit 1; a failure to read the glyphs, open or read the index, or write
    /// the report is `<err glyph> Failed to get status: <message>` on stderr, exit 1. Glyphs are the request's.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_status(self, call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

/// Reads the request's glyphs and words, opens the index root in the request's data folder and prints the report;
/// the exit code.
fn answer_status(handler: &StatusCliCommand, call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let request = call.request;
    let g = match serde_json::from_value::<GlyphChoice>(request.glyphs.clone()) {
        Ok(choice) => choice.glyphs(),
        Err(error) => return failed(&ASCII_GLYPHS, err, &format!("invalid glyphs: {error}")),
    };
    let args = match parse_status_args(&request.args) {
        Ok(args) => args,
        Err(message) => {
            let _ = writeln!(err, "{message}");
            return 1;
        }
    };
    let project_path = &call.index_root;
    let mismatch = (handler.mismatch)(&request.start, project_path);
    let folder = request.folder.as_deref();
    let facts = call.projects.open_in(project_path, folder).and_then(|handle| {
        handle.answer(|project| (handler.read)(project, project_path, folder, mismatch))
    });
    let written = facts.and_then(|read| write_answer(read, args.json, &g, out).map_err(|e| e.to_string()));
    match written {
        Ok(()) => 0,
        Err(message) => failed(&g, err, &message),
    }
}

/// The report of a settled read, its states in the facts (rule 53); or, when every try saw the index change, the
/// unsettled answer naming the last states seen (rule 54). Either ends with a newline.
fn write_answer(read: StateRead<StatusFacts>, json: bool, g: &Glyphs, out: &mut dyn Write) -> io::Result<()> {
    match read {
        StateRead::Read { value, states } => {
            let facts = StatusFacts { layer_states: states, ..value };
            if json {
                writeln!(out, "{}", render_status_json(&facts))
            } else {
                render_status_text(&facts, g, out)
            }
        }
        StateRead::Unsettled { states } if json => writeln!(out, "{}", unsettled_json(&states)),
        StateRead::Unsettled { states } => writeln!(out, "{}", unsettled_text(&states)),
    }
}

/// `<red err glyph> Failed to get status: <message>` on `err`; exit 1.
fn failed(g: &Glyphs, err: &mut dyn Write, message: &str) -> i32 {
    let _ = writeln!(err, "{} Failed to get status: {message}", g.colors.paint(g.colors.red, g.err));
    1
}
