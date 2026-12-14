use ::tool_protocol::ToolResult;
use graph_data::{IndexCompletion, LayerId, LayerState};
use store_types::StateRead;

use tool_support_answers::*;
use tool_support_completeness::Completeness;

fn state(revision: Option<&str>, writes: u64, completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion,
    }
}

fn answer(body: &str, tail: &str, completeness: Option<Completeness>) -> OneStateAnswer {
    OneStateAnswer::Answer { body: body.to_string(), tail: tail.to_string(), completeness, used: Vec::new() }
}

#[test]
fn one_state_text_ends_an_answer_with_its_completeness_and_index_lines() {
    let complete = || vec![state(Some("rev"), 2, IndexCompletion::Complete)];
    let rows = [
        (
            "failed answer as it is",
            StateRead::Read { value: OneStateAnswer::Failed(ToolResult::text("as it was")), states: complete() },
            vec![],
            "as it was",
        ),
        (
            "completeness line then index line",
            StateRead::Read {
                value: answer("Body", "\n\nnote", Some(Completeness::default())),
                states: complete(),
            },
            vec![],
            "Body\n\nnote\n\nComplete.\nIndex: rev write 2",
        ),
        (
            "stale files without a completeness line",
            StateRead::Read { value: answer("Body", "", None), states: complete() },
            vec!["src/a.rs", "src/b.rs"],
            "Body\n\nStale: src/a.rs\nStale: src/b.rs\nIndex: rev write 2",
        ),
        (
            "no stale file and no completeness line",
            StateRead::Read { value: answer("Body", "\n\nnote", None), states: complete() },
            vec![],
            "Body\n\nnote\n\nIndex: rev write 2",
        ),
        (
            "unfinished layer and a stale file",
            StateRead::Read {
                value: answer("Body", "", Some(Completeness::default())),
                states: vec![state(None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs"],
            "Body\n\nMay be missing edges: 1 file differs on disk from the index: src/a.rs; \
             the index's last build or sync did not finish\nStale: src/a.rs\nIndex: no revision write 0",
        ),
        (
            "no completeness from an unfinished layer gives incomplete-index alone",
            StateRead::Read {
                value: answer("Body", "\n\nnote", None),
                states: vec![state(None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs"],
            "Body\n\nnote\n\nMay be missing edges: the index's last build or sync did not finish\n\
             Stale: src/a.rs\nIndex: no revision write 0",
        ),
        (
            "two layers",
            StateRead::Read {
                value: answer("Body", "", None),
                states: vec![
                    state(Some("top"), 3, IndexCompletion::Complete),
                    state(Some("base"), 7, IndexCompletion::Complete),
                ],
            },
            vec![],
            "Body\n\nIndex: top write 3\nIndex: base write 7",
        ),
        (
            "unsettled",
            StateRead::Unsettled { states: vec![state(Some("rev"), 5, IndexCompletion::Complete)] },
            vec![],
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: rev write 5",
        ),
    ];
    for (name, outcome, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(one_state_text(outcome, &stale).content[0].text, expected, "{name}");
    }
    // The fork cuts the 20,000-unit body once at 15,000: its last newline there is at 14,999 (past 80%), so it
    // keeps 149 lines and the 99 x's of the 150th; the end follows the cut whole.
    let line = format!("{}\n", "x".repeat(99));
    let body = line.repeat(200);
    let kept = format!("{}{}\n\n... (output truncated)", line.repeat(149), "x".repeat(99));
    let cut_rows = [
        (
            "complete",
            Some(Completeness::default()),
            complete(),
            vec![],
            "\n\nMay be missing edges: cut short by the 15,000-unit output cap\nIndex: rev write 2",
        ),
        (
            "a stale file",
            None,
            complete(),
            vec!["src/a.rs".to_string()],
            "\n\nStale: src/a.rs\nIndex: rev write 2",
        ),
        (
            "no completeness from an unfinished layer is not cut short",
            None,
            vec![state(None, 0, IndexCompletion::Incomplete)],
            vec![],
            "\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0",
        ),
    ];
    for (name, completeness, states, stale, end) in cut_rows {
        let long = StateRead::Read { value: answer(&body, "", completeness), states };
        assert_eq!(one_state_text(long, &stale).content[0].text, format!("{kept}{end}"), "{name}");
    }
}
