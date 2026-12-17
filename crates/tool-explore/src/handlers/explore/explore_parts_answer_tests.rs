// codechi:test rit
use super::explore_parts::Settled;
use super::explore_parts_answer::answer;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};
use ::tool_support::handlers::xiu::RevisionMove;
use std::cell::RefCell;
use std::path::Path;

/// A read that never settled answers the unsettled completeness line (`cut-short` alone here: every state is complete;
/// SPEC-ting-server rule 46), the `Folder:` line when the revision moved, then the `Index:` lines of the last states
/// seen, with no emission and no files noted for the tokens-saved estimate.
#[test]
fn explore_parts_answer_unsettled_rows() {
    let moved = |head: Option<&str>| Some(RevisionMove { recorded: "<A>".into(), head: head.map(str::to_string) });
    let rows = [
        (
            "unsettled, moved",
            moved(Some("<B>")),
            "May be missing edges: cut short by the index changing during all 3 reads\nFolder: <B>\nIndex: pin write 7",
        ),
        (
            "unsettled, moved to no revision",
            moved(None),
            "May be missing edges: cut short by the index changing during all 3 reads\nFolder: no revision\nIndex: pin write 7",
        ),
        (
            "unsettled, not moved",
            None,
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: pin write 7",
        ),
    ];
    for (name, moved, expected) in rows {
        let states = vec![LayerState {
            layer: LayerId::new("/repo/.ccting/ccting.db"),
            recorded_revision: Some("pin".to_string()),
            writes: 7,
            completion: IndexCompletion::Complete,
        }];
        let files = RefCell::new(vec!["noted/before.ts".to_string()]);
        let (result, emission) =
            answer(Path::new("/repo"), Settled::Explore((StateRead::Unsettled { states }, Vec::new(), moved)), &files);
        assert!(emission.is_none(), "{name}: emission");
        assert!(!result.is_error, "{name}: is_error");
        assert_eq!(result.content[0].text, expected, "{name}");
        assert_eq!(files.into_inner(), ["noted/before.ts"], "{name}: files");
    }
}
