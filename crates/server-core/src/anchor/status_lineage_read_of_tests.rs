use super::status_fixture::{layer, state, StatusVcs};
use super::status_lineage_read_of;
use crate::projects::{StatusLineageRead::{NotRead, Read}, StatusLineageRow, StatusLineageRowGraph};
use ::repo_state::{Lineage, VcsError};
use ::store::registry::StoreState;
use std::path::Path;

#[test]
fn status_lineage_read_of_distinguishes_unread_from_flat_and_layered() {
    let state = state();
    let row = StatusLineageRow {
        branch: Some("main".into()), parent: None, scope_digest: Some("one".into()),
        newest: None,
        in_progress: None,
        pinned: Some(StatusLineageRowGraph { identity: Some("base".into()), commit: "commit".into(), state: StoreState::Published }),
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
