use crate::engine::Engine;
use ::server_core::protocol::CliCommandAnswer;
use ::store::location::database_path_in;
use ::store::{LayerId, StateRead};
use ::tool_support::handlers::{one_state_json_with_folder, one_state_text_with_folder, stale_layer_answer};
use ::tool_support::project::with_indexed_project;
use std::path::Path;

pub(super) fn updating_answer(
    engine: &Engine,
    root: &Path,
    folder: Option<&str>,
    judged: bool,
    json: bool,
) -> Result<CliCommandAnswer, String> {
    let handle = engine.projects.open_in(root, folder)?;
    let read = with_indexed_project(handle.as_ref(), |project| {
        project.graph().store().read_one_state(|_| Ok(()))
    })
    .ok_or_else(|| format!("No indexed project for {}", root.display()))?
    .map_err(|error| error.to_string())?;
    let states = match read {
        StateRead::Read { states, .. } | StateRead::Unsettled { states } => states,
    };
    let guidance = stale_layer_answer(&LayerId::new(database_path_in(root, folder)), states, judged);
    let result = if json {
        one_state_json_with_folder(guidance, &[], None)
    } else {
        one_state_text_with_folder(guidance, &[], None)
    };
    let mut stdout: String = result.content.into_iter().map(|item| item.text).collect();
    stdout.push('\n');
    Ok(CliCommandAnswer { stdout, exit_code: 0, kind: result.kind, ..Default::default() })
}
