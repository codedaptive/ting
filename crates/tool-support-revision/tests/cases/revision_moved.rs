use ccvcslib::{Vcs, VcsError};
use vcs_steps::Step;
use vcs_fake::Repository;
use ::graph_api::{IndexCompletion, LayerId, LayerState};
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

#[test]
fn revision_moved_reports_a_head_that_differs_from_the_top_layers_record() {
    let root = Path::new("/repo");
    let vcs = Repository::default();
    vcs.make_repository(root).unwrap();
    let first = vcs.commit_index(root, "a", "a@b", "first").unwrap().0;
    let later = Path::new("/later");
    vcs.apply(root, Step::Link(later)).unwrap();
    let second = vcs.commit_index(later, "a", "a@b", "second").unwrap().0;
    let (first, second) = (first.as_str(), second.as_str());
    let moved =
        |recorded: &str, head: &str| Some(RevisionMove { recorded: recorded.into(), head: Some(head.into()) });
    let no_head = |recorded: &str| Some(RevisionMove { recorded: recorded.into(), head: None });
    let unborn = Repository::default();
    unborn.make_repository(root).unwrap();
    let failed = Repository::default();
    failed.apply(root, Step::Fail("revision", VcsError::Unavailable)).unwrap();
    let rows = [
        ("checkout to an older commit", vec![state(Some(second))], &vcs, moved(second, first)),
        ("same revision", vec![state(Some(first))], &vcs, None),
        (
            "same revision, recorded with a newline",
            vec![state(Some(&format!("{first}\n")))],
            &vcs,
            None,
        ),
        ("full write in flight", vec![state(Some(""))], &vcs, moved("", first)),
        ("never recorded", vec![state(None)], &vcs, None),
        ("no states", vec![], &vcs, None),
        ("HEAD unreadable", vec![state(Some(second))], &failed, no_head(second)),
        ("unborn HEAD", vec![state(Some(second))], &unborn, no_head(second)),
        ("full write in flight, unborn HEAD", vec![state(Some(""))], &unborn, None),
        ("full write in flight, HEAD unreadable", vec![state(Some(""))], &failed, None),
        ("only the top layer is read", vec![state(Some(first)), state(Some(second))], &vcs, None),
        (
            "top layer moved, base level",
            vec![state(Some(second)), state(Some(first))],
            &vcs,
            moved(second, first),
        ),
    ];
    for (name, states, vcs, expected) in rows {
        assert_eq!(revision_moved(vcs, root, &states), expected, "{name}");
    }
}
