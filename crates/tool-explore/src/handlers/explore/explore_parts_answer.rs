use super::explore_parts::Settled;
use crate::explore::session::ExploreEmission;
use ::server_core::protocol::ToolResult;
use ::store::StateRead;
use ::tool_support::handlers::{one_state_text_with_folder, stale_with_moved, tool_failure, OneStateAnswer};
use std::cell::RefCell;
use std::path::Path;

pub(super) fn answer(
    root: &Path,
    read: Settled,
    files: &RefCell<Vec<String>>,
) -> (ToolResult, Option<ExploreEmission>) {
    let (outcome, stale, moved, pending) = match read {
        Settled::Explore(read) => read,
        Settled::Guidance(guidance, moved, pending) => {
            return (one_state_text_with_folder(guidance, &[], moved.as_ref(), Some(pending)), None);
        }
    };
    match outcome {
        StateRead::Read { value: Ok((answer, used, _)), states } => {
            let stale = stale_with_moved(root, stale, moved.as_ref(), &used);
            if let Some((diagnostics, report)) = &answer.diagnostics {
                diagnostics.emit(report);
            }
            files.replace(answer.section_paths);
            let mut emission = answer.emission;
            let result = one_state_text_with_folder(
                StateRead::Read {
                    value: OneStateAnswer::Answer {
                        body: String::new(),
                        tail: answer.text,
                        completeness: None,
                        used,
                    },
                    states,
                },
                &stale,
                moved.as_ref(),
                Some(pending),
            );
            emission.response_bytes = result.content[0].text.encode_utf16().count() as u64;
            (result, Some(emission))
        }
        StateRead::Read { value: Err(message), .. } => (tool_failure(&message), None),
        StateRead::Unsettled { states } => {
            let read = StateRead::Unsettled { states };
            (one_state_text_with_folder(read, &[], moved.as_ref(), Some(pending)), None)
        }
    }
}
