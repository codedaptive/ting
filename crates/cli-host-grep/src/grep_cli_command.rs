//! `GrepCliCommand`: the `<program> grep` command answered in the machine server (server spec rule 39).

use cli_host_patterns::GrepCliArgs;
use super::grep_usage::grep_usage;
use cli_host_patterns::parse_grep_args;
use cli_host_patterns::write_grep_answer;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_grep::grep::grep_index;
use ::store::StateRead;
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::folder::{is_outside_folder, is_partial_index, outside_folder_text};
use ::tool_support::handlers::{one_state_json, one_state_text, stale_layer_read};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::tool_support::text_search::{GrepError, GrepOptions};
use std::io::Write;

/// The `grep` command's `CliCommand`, registered under `grep`.
pub struct GrepCliCommand;

impl CliCommand for GrepCliCommand {
    /// What `grep_command` prints for the request's words, searched in one state of the index at the call's
    /// `index_root` (SPEC-ting-server rule 54), opened through the server's table in the request's data folder
    /// (`folder`, its raw `CCTING_DIR`): exit 0 for an answer, zero hits and the guidance for an overlay layer not
    /// caught up over its base's new revision (rule 11) included; 1 with `✗` lines on stderr for bad arguments (plus
    /// the usage), a failed open, any other store error from the read, a bad pattern or scope, or a failed search. An
    /// answer ends with rule 53's and rule 56's lines: the
    /// `incomplete-index` completeness line when the index is incomplete or unrecorded, a `Stale:` line for each
    /// file of its hits that differs on disk and the `Index:` lines of the state read, after the hits on stdout or
    /// after the zero-hit note on stderr; in `--json` they are the `completeness` (only then), `indexState` and
    /// `staleFiles` members. A read whose
    /// every try saw the index change is cut short, exit 0: the `cut-short` completeness line and the `Index:` lines.
    /// It calls `grep_index` and the grep formatters rather than the MCP handler, which answers a bad pattern, a bad
    /// scope and zero hits alike as success text, where the exit codes tell them apart. An `--in` scope with nothing
    /// indexed under it that lies outside a partial folder (`is_outside_folder`) is reported as
    /// `outside_folder_text`, still exit 1: the CLI says it cannot search there, where the MCP form answers it as
    /// success text since MCP has no exit code. An answer from a partial folder (`is_partial_index`) carries the
    /// partial-index sign after the whole answer. A CLI command has no session focus.
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_grep(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
        }
    }
}

fn answer_grep(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
use super::grep_options::GREP_OPTIONS;
use cli_host_forms::command_help;

    let parsed = match parse_grep_args(&call.request.args) {
        Ok(Some(parsed)) => parsed,
        Ok(None) => return command_help("grep", &GREP_OPTIONS, out, err),
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return 1;
        }
    };
    let root = &call.index_root;
    let searched = call.projects.open_in(root, call.request.folder.as_deref()).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| search(project, &parsed, out, err))
            .ok_or_else(|| format!("the project at {} is not an indexed project", root.display()))
    });
    searched.unwrap_or_else(|message| {
        let _ = writeln!(err, "✗ {message}");
        1
    })
}

/// The search with the parsed options in one state of the index (`IndexedProject::read_state`;
/// SPEC-ting-server rule 54), its scope error restated for a scope outside a partial folder, with the records of
/// the files its hits are in; the files among them that differ on disk (`stale_files`, tested after the read), and the
/// outcome, written by `write_grep_answer`. A read that failed over an overlay layer not caught up over its base's new
/// revision answers on `out`, exit 0, the guidance naming that layer with no completeness of its own, grep not being a
/// rule 45 answer (`stale_layer_read`, rendered by `one_state_text` or `one_state_json`; rule 11). Any other store
/// error from the read is one `✗` line on `err`, exit 1.
fn search(project: &IndexedProject, parsed: &GrepCliArgs, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let options = GrepOptions {
        in_prefix: parsed.in_prefix.clone(),
        fixed: parsed.fixed,
        ignore_case: parsed.ignore_case,
        strict: parsed.strict,
        ..GrepOptions::default()
    };
    let read = project.read_state(|p| {
        let answer = match (grep_index(p, &parsed.pattern, &options), options.in_prefix.as_deref()) {
            (Err(GrepError::Scope(_)), Some(prefix)) if is_outside_folder(p.root(), prefix) => {
                Err(GrepError::Scope(outside_folder_text(prefix)))
            }
            (answer, _) => answer,
        };
        let used = match &answer {
            Ok(result) => used_records(p, result.groups.iter().map(|group| group.path.as_str())),
            Err(_) => Vec::new(),
        };
        Ok((answer, used))
    });
    let (read, stale) = match read {
        Ok(StateRead::Read { value: (answer, used), states }) => {
            (StateRead::Read { value: answer, states }, stale_files(project.root(), &used))
        }
        Ok(StateRead::Unsettled { states }) => (StateRead::Unsettled { states }, Vec::new()),
        Err(error) => {
            let Some(guidance) = stale_layer_read(project, false) else {
                let _ = writeln!(err, "✗ {error}");
                return 1;
            };
            let answer = if parsed.json { one_state_json(guidance, &[]) } else { one_state_text(guidance, &[]) };
            let text: String = answer.content.into_iter().map(|item| item.text).collect();
            let _ = writeln!(out, "{text}");
            return 0;
        }
    };
    let answered = !matches!(read, StateRead::Read { value: Err(_), .. });
    let partial = answered && is_partial_index(project);
    write_grep_answer(read, &stale, &parsed.pattern, parsed.json, partial, out, err)
}
