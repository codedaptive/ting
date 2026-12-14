//! `suspects_parts`: the parts of a `suspects` answer, read in one state of the index.

use super::{run_suspects, SuspectsArgs};
use ::resolve_base_store::StoreContext;
use ::tool_protocol::ProjectHandle;
use tool_support_state::used_records;
use tool_support_arguments::tool_failure;
use tool_support_answers::OneStateAnswer;

/// The ranked suspects of `project` for checked `args` (fork `suspectsTool.handle`), as `handle_suspects` runs it
/// inside one state: the report in `args.format` (`run_suspects`) is the `body`, which the text answer may cut and
/// the JSON answer never does. The project's facts are read through a `StoreContext` over its store and root. Its
/// used files are the files the shown targets and edges name (`used_records`); it has no completeness line of its own. A failed
/// store read is `Failed` (`tool_failure`).
pub(crate) fn suspects_parts(project: &dyn ProjectHandle, args: &SuspectsArgs) -> OneStateAnswer {
    let store = project.graph();
    let (suspects, body) = match run_suspects(store, &StoreContext::new(store, project.root()), args) {
        Ok(found) => found,
        Err(error) => return OneStateAnswer::Failed(tool_failure(&error.to_string())),
    };
    let files = suspects.iter().flat_map(|suspect| {
        std::iter::once(suspect.target_file.as_str()).chain(suspect.edges.iter().map(|edge| edge.caller_file.as_str()))
    });
    let used = used_records(project, files);
    OneStateAnswer::Answer { body, tail: String::new(), completeness: None, used }
}
