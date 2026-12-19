//! `GrepCliCommand`: the `<program> grep` command answered in the machine server (server spec rule 39).

use super::grep_cli_args::GrepCliArgs;
use super::grep_usage::grep_usage;
use super::parse_grep_args::parse_grep_args;
use super::write_grep_answer::write_grep_answer;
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
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let exit_code = answer_grep(call, &mut out, &mut err);
        CliCommandAnswer {
            stdout: String::from_utf8_lossy(&out).into_owned(),
            stderr: String::from_utf8_lossy(&err).into_owned(),
            exit_code,
            ..Default::default()
        }
    }
}

fn answer_grep(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    use super::grep_options::GREP_OPTIONS;
    use crate::tool_forms::command_help;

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
