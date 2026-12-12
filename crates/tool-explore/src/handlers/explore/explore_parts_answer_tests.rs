use super::explore_parts::Settled;
use super::explore_parts_answer::answer;
use super::rendering::ExploreAnswer;
use crate::explore::session::ExploreEmission;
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

#[test]
fn settled_explore_counts_pending_references_in_the_emission() {
    let value = ExploreAnswer {
        text: "Body".into(),
        emission: ExploreEmission {
            project_root: "/repo".into(),
            query: "target".into(),
            files: vec![],
            source_bytes: 0,
            response_bytes: 0,
        },
        section_paths: vec![],
        diagnostics: None,
    };
    let states = vec![LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: Some("pin".into()),
        writes: 7,
        completion: IndexCompletion::Complete,
    }];
    let outcome = StateRead::Read { value: Ok((value, vec![], false, 1)), states };
    let read = Settled::Explore((outcome, vec![], None));
    let (result, emission) = answer(Path::new("/repo"), read, &RefCell::default());
    let expected = "Body\n\nMay be missing edges: the index's last build or sync did not finish, and a sync is finishing it: 1 reference waits for resolution\nIndex: pin write 7";
    assert_eq!(result.content[0].text, expected);
    assert_eq!(emission.unwrap().response_bytes, u64::try_from(expected.len()).unwrap());
}
