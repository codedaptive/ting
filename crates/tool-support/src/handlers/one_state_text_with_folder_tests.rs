use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::handlers::xiu::RevisionMove;

fn state(revision: &str, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some(revision.to_string()),
        writes,
        completion: IndexCompletion::Complete,
    }
}

fn incomplete_state(revision: &str, writes: u64) -> LayerState {
    LayerState { completion: IndexCompletion::Incomplete, ..state(revision, writes) }
}

fn answer(tail: &str) -> OneStateAnswer {
    OneStateAnswer::Answer { body: "Body".to_string(), tail: tail.to_string(), completeness: None, used: Vec::new() }
}

#[test]
fn one_state_text_with_folder_names_the_folders_revision_before_the_index_lines() {
    let moved = |head: Option<&str>| Some(RevisionMove { recorded: "second".into(), head: head.map(str::to_string) });
    let guidance = OneStateAnswer::Answer {
        body: String::new(),
        tail: "Call again shortly.".to_string(),
        completeness: None,
        used: Vec::new(),
    };
    let unsettled = "May be missing edges: cut short by the index changing during all 3 reads";
    let rows = [
        (
            "moved head between Stale: and Index:",
            StateRead::Read { value: answer(""), states: vec![state("second", 1)] },
            vec!["src/x.rs"],
            moved(Some("first")),
            "Body\n\nStale: src/x.rs\nFolder: first\nIndex: second write 1".to_string(),
        ),
        (
            "no head",
            StateRead::Read { value: answer(""), states: vec![state("second", 1)] },
            vec!["src/x.rs"],
            moved(None),
            "Body\n\nStale: src/x.rs\nFolder: no revision\nIndex: second write 1".to_string(),
        ),
        (
            "no stale file",
            StateRead::Read { value: answer("\n\nnote"), states: vec![state("second", 1)] },
            vec![],
            moved(Some("first")),
            "Body\n\nnote\n\nFolder: first\nIndex: second write 1".to_string(),
        ),
        (
            "two layers name the folder once",
            StateRead::Read { value: answer(""), states: vec![state("top", 3), state("base", 7)] },
            vec![],
            moved(Some("first")),
            "Body\n\nFolder: first\nIndex: top write 3\nIndex: base write 7".to_string(),
        ),
        (
            "guidance in place of entries names the folder",
            StateRead::Read { value: guidance, states: vec![state("top", 1), state("base", 2)] },
            vec![],
            moved(Some("first")),
            "Call again shortly.\n\nFolder: first\nIndex: top write 1\nIndex: base write 2".to_string(),
        ),
        (
            "unsettled names the folder before the index lines",
            StateRead::Unsettled { states: vec![state("second", 5)] },
            vec![],
            moved(Some("first")),
            format!("{unsettled}\nFolder: first\nIndex: second write 5"),
        ),
        (
            "unsettled with no head",
            StateRead::Unsettled { states: vec![state("second", 5)] },
            vec![],
            moved(None),
            format!("{unsettled}\nFolder: no revision\nIndex: second write 5"),
        ),
        (
            "unsettled with no move has no folder line",
            StateRead::Unsettled { states: vec![state("second", 5)] },
            vec![],
            None,
            format!("{unsettled}\nIndex: second write 5"),
        ),
        (
            "unsettled from an incomplete index adds incomplete-index",
            StateRead::Unsettled { states: vec![incomplete_state("second", 5)] },
            vec![],
            moved(Some("first")),
            format!("{unsettled}; the index's last build or sync did not finish\nFolder: first\nIndex: second write 5"),
        ),
    ];
    for (name, outcome, stale, moved, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(
            one_state_text_with_folder(outcome, &stale, moved.as_ref(), None).content[0].text,
            expected,
            "{name}"
        );
    }
}

#[test]
fn counted_text_uses_the_pending_count_only_when_supplied() {
    let old = "the index's last build or sync did not finish";
    let detail = "the index's last build or sync did not finish, and a sync is finishing it";
    for (completion, pending, judged, expected) in [
        (IndexCompletion::Incomplete, None, false, Some(old.to_string())),
        (IndexCompletion::Incomplete, Some(0), false, Some(detail.to_string())),
        (IndexCompletion::Complete, Some(1), true, Some(format!("{detail}: 1 reference waits for resolution"))),
        (
            IndexCompletion::Complete, Some(166980), false,
            Some(format!("{detail}: 166,980 references wait for resolution")),
        ),
        (IndexCompletion::Complete, Some(0), false, None),
    ] {
        let value = OneStateAnswer::Answer {
            body: "Body".into(),
            tail: String::new(),
            completeness: judged.then(crate::completeness::Completeness::default),
            used: Vec::new(),
        };
        let states = vec![LayerState { completion, ..state("pin", 1) }];
        let result = one_state_text_with_folder(StateRead::Read { value, states }, &[], None, pending);
        let line = expected.map(|s| format!("May be missing edges: {s}\n")).unwrap_or_default();
        assert_eq!(result.content[0].text, format!("Body\n\n{line}Index: pin write 1"), "{pending:?}");
    }
}
