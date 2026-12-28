use super::status_fixture::{layer, state, StatusVcs};
use super::status_lineage_read_of;
use crate::projects::{StatusLineageRead::{NotRead, Read}, StatusLineageRow};
use ::repo_state::{Lineage, VcsError};
use ::store::registry::{LineageGraph, LineageNewest, LineageStep, StoreState};
use std::path::Path;

#[test]
fn status_lineage_read_of_distinguishes_unread_from_flat_and_layered() {
    let state = state();
    let row = StatusLineageRow {
        step: LineageStep {
            repository: "common".into(), branch: "main".into(), parent: None, scope_digest: "one".into(),
        },
        graphs: LineageNewest {
            newest: None,
            in_progress: None,
            pinned: Some(LineageGraph { graph_id: 3, commit: "commit".into(), state: StoreState::Published }),
        },
    };
    for (snapshot, answer, expected) in [
        (None, Ok(Lineage::Flat), NotRead),
        (Some(&state), Err(VcsError::Unavailable), NotRead),
        (Some(&state), Ok(Lineage::Flat), Read(vec![])),
        (Some(&state), Ok(Lineage::Layers(vec![layer("main"), layer("own")])), Read(vec![row])),
    ] {
        assert_eq!(
            status_lineage_read_of(&StatusVcs(answer.clone()), snapshot, Path::new("repo"), Some(".data")),
            expected,
            "{answer:?}, registry present: {}", snapshot.is_some()
        );
    }
}
