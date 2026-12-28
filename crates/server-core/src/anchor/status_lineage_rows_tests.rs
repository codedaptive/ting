use super::status_fixture::{layer, state, StatusVcs};
use super::status_lineage_rows;
use ::repo_state::{Layer, Lineage, Revision, VcsError};
use ::store::registry::StoreState;
use std::path::Path;

#[test]
fn status_lineage_rows_follow_current_pins_root_first_without_the_own_level() {
    let state = state();
    let mut beside = state.clone();
    beside.graphs[0].state = StoreState::Preparing;
    beside.own_layers[0].generations[1].pins.push("unpinned".into());
    let mut only = beside.clone();
    only.graphs.retain(|graph| graph.graph_id == 9);
    let own = Layer { base: Some(Revision("fork".into())), ..layer("own") };
    let pair = Ok(Lineage::Layers(vec![layer("main"), own]));
    let main = ("common", "main", None, Some(("one", 3)));
    let middle = ("common", "work", Some("base"), Some(("two", 5)));
    for (name, snapshot, answer, expected) in [
        ("chain", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work"), layer("own")])), Some(vec![main, middle])),
        ("omit own", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work")])), Some(vec![main])),
        ("wrong parent", &state, Ok(Lineage::Layers(vec![layer("work"), layer("own")])), Some(vec![])),
        ("flat", &state, Ok(Lineage::Flat), Some(vec![])),
        ("unborn", &state, Err(VcsError::Failed("no commit".into())), Some(vec![])),
        ("failed", &state, Err(VcsError::Unavailable), None),
        ("preparing only", &only, pair.clone(), Some(vec![("required-common", "main", None, None)])),
        ("preparing beside published", &beside, pair, Some(vec![main])),
    ] {
        let rows = status_lineage_rows(&StatusVcs(answer), snapshot, Path::new("repo"), Some(".data"));
        let actual = rows.as_ref().map(|rows| {
            rows.iter().map(|row| (
                Path::new(&row.step.repository).file_name().unwrap().to_str().unwrap(),
                row.step.branch.as_str(),
                row.step.parent.as_deref(),
                row.graphs.pinned.as_ref().map(|pin| (row.step.scope_digest.as_str(), pin.graph_id)),
            )).collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{name}");
    }
}
