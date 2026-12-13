use ccvcslib::{Revision, VcsError};
use vcs_fake::Repository;
use ::store::{IndexCompletion, LayerId, LayerState};
use std::path::Path;
use tool_support_revision::revision_move::RevisionMove;
use tool_support_revision::revision_moved::revision_moved;

fn state(revision: Option<&str>) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.ccting/ccting.db"),
        recorded_revision: revision.map(str::to_string),
        writes: 1,
        completion: IndexCompletion::Complete,
    }
}

const FIRST: &str = "1111111111111111111111111111111111111111";
const SECOND: &str = "2222222222222222222222222222222222222222";

#[test]
fn revision_moved_reports_a_head_that_differs_from_the_top_layers_record() {
    let moved =
        |recorded: &str, head: &str| Some(RevisionMove { recorded: recorded.into(), head: Some(head.into()) });
    let no_head = |recorded: &str| Some(RevisionMove { recorded: recorded.into(), head: None });
    let rows = [
        ("checkout to an older commit", vec![state(Some(SECOND))], Some(FIRST), moved(SECOND, FIRST)),
        ("same revision", vec![state(Some(FIRST))], Some(FIRST), None),
        (
            "same revision, HEAD with a newline",
            vec![state(Some(FIRST))],
            Some("1111111111111111111111111111111111111111\n"),
            None,
        ),
        ("full write in flight", vec![state(Some(""))], Some(FIRST), moved("", FIRST)),
        ("never recorded", vec![state(None)], Some(FIRST), None),
        ("no states", vec![], Some(FIRST), None),
        ("HEAD unreadable", vec![state(Some(SECOND))], None, no_head(SECOND)),
        ("HEAD blank", vec![state(Some(SECOND))], Some("  \n"), no_head(SECOND)),
        ("full write in flight, HEAD blank", vec![state(Some(""))], Some(""), None),
        ("full write in flight, HEAD unreadable", vec![state(Some(""))], None, None),
        ("only the top layer is read", vec![state(Some(FIRST)), state(Some(SECOND))], Some(FIRST), None),
        (
            "top layer moved, base level",
            vec![state(Some(SECOND)), state(Some(FIRST))],
            Some(FIRST),
            moved(SECOND, FIRST),
        ),
    ];
    for (name, states, head, expected) in rows {
        let vcs = Repository { revision: Some(head.map(|s| Revision(s.into())).ok_or(VcsError::Unavailable)), ..Default::default() };
        assert_eq!(revision_moved(&vcs, Path::new("/repo"), &states), expected, "{name}");
    }
}
