//! `settled_files`: the files a one-state read credits to the tokens-saved baseline, taken only from a settled answer.
//! No sibling test: its outcome comes from a read of a real store. crates/tessera/tests/tools/tool_tokens_saved_noting.rs
//! proves its settled, unsettled and failed arms through `answer_noting_in_one_state`; the node cases of
//! tool_tokens_saved_record.rs prove node's settled credit, which node's answer takes from it directly.

use tool_protocol::ProjectHandle;
use shared_model::FileRecord;
use graph_data::StateRead;

use tool_support_answers::OneStateAnswer;

/// The files `take` gives from the `body` and `used` records of `outcome`'s answer, when the read settled on an
/// `Answer` and no overlay layer of `project` is behind its base (`graph_api::stale_layer_states`); otherwise
/// none. An unsettled read, a failed one and the catch-up guidance print no rows, so they credit no files (server
/// spec rule 25).
pub fn settled_files(
    project: &dyn ProjectHandle,
    outcome: &StateRead<OneStateAnswer>,
    take: impl FnOnce(&str, &[FileRecord]) -> Vec<String>,
) -> Vec<String> {
    match outcome {
        StateRead::Read { value: OneStateAnswer::Answer { body, used, .. }, .. }
            if graph_api::stale_layer_states(project.graph()).is_none() =>
        {
            take(body, used)
        }
        _ => Vec::new(),
    }
}
