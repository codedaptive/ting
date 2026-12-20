use super::grep_cli_args::GrepCliArgs;
use super::grep_usage::grep_usage;
use super::parse_grep_args::parse_grep_args;
use super::write_grep_answer::write_grep_answer;
use ::cli_support::{write_tool_answer, Answered};
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{CliCommand, CliCommandAnswer, CliCommandCall};
use ::tool_grep::grep::grep_index;
use ::store::{StateRead, StoreError};
use ::tool_support::completeness::{stale_files, used_records};
use ::tool_support::folder::{is_outside_folder, is_partial_index, outside_folder_text};
use ::tool_support::handlers::{one_state_json_with_folder, one_state_text_with_folder, stale_layer_read, OneStateAnswer};
use ::tool_support::project::{with_indexed_project, IndexedProject};
use ::tool_support::text_search::{GrepError, GrepOptions};
use std::io::Write;

pub struct GrepCliCommand;

impl CliCommand for GrepCliCommand {
    fn answer(&self, call: &CliCommandCall<'_>) -> CliCommandAnswer {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let answered = answer_grep(call, &mut out, &mut err);
        answered.into_cli_answer(&out, &err)
    }
}

fn answer_grep(call: &CliCommandCall<'_>, out: &mut dyn Write, err: &mut dyn Write) -> Answered {
    use super::grep_options::GREP_OPTIONS;
    use crate::tool_forms::command_help;

    let parsed = match parse_grep_args(&call.request.args) {
        Ok(Some(parsed)) => parsed,
        Ok(None) => return command_help("grep", &GREP_OPTIONS, out, err).into(),
        Err(error) => {
            let _ = write!(err, "✗ {error}\n{}", grep_usage());
            return Answered::from(1);
        }
    };
    let root = &call.index_root;
    let searched = call.projects.open_in(root, call.request.folder.as_deref()).and_then(|handle| {
        with_indexed_project(handle.as_ref(), |project| search(project, &parsed, out, err))
            .ok_or_else(|| format!("the project at {} is not an indexed project", root.display()))
    });
    searched.unwrap_or_else(|message| {
        let _ = writeln!(err, "✗ {message}");
        Answered::from(1)
    })
}

fn search(project: &IndexedProject, parsed: &GrepCliArgs, out: &mut dyn Write, err: &mut dyn Write) -> Answered {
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
            let guidance = stale_layer_read(project, false);
            let waiting = guidance.as_ref().map_or(0, |read| project.waiting_for_read(read));
            return answer_stale_grep(guidance, waiting, parsed.json, &error, out, err);
        }
    };
    let answered = !matches!(read, StateRead::Read { value: Err(_), .. });
    let partial = answered && is_partial_index(project);
    let waiting = project.waiting_for_read(&read);
    write_grep_answer(read, &stale, waiting, &parsed.pattern, parsed.json, partial, out, err).into()
}

pub(super) fn answer_stale_grep(
    guidance: Option<StateRead<OneStateAnswer>>,
    waiting: usize,
    json: bool,
    error: &StoreError,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Answered {
    let result = guidance.ok_or_else(|| error.to_string()).and_then(|guidance| {
        let answer = if json {
            one_state_json_with_folder(guidance, &[], None, waiting)
        } else {
            one_state_text_with_folder(guidance, &[], None, waiting)
        };
        write_tool_answer(answer, out)
    });
    result.unwrap_or_else(|message| {
        let _ = writeln!(err, "✗ {message}");
        Answered::from(1)
    })
}
