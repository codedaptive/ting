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
    let mut required = state.clone();
    required.own_layers[0].generations[1].pins = vec!["base".into(), "top".into()];
    let mut graph = required.graphs[1].clone();
    graph.graph_id = 12;
    graph.identity = Some("required-middle".into());
    graph.repository = ::repo_state::git_common_dir(&StatusVcs(Ok(Lineage::Flat)), Path::new("repo")).unwrap().to_string_lossy().into_owned();
    graph.commit = "fork".into();
    graph.scope_digest = "37bfa24e084234c0577303cc56124d5d3cc2842a05774de098aa06d729e3560b".into();
    required.graphs.push(graph);
    let mut top = required.graphs[1].clone();
    top.graph_id = 13;
    top.identity = Some("top".into());
    top.branches = vec!["top".into()];
    top.parent = Some("required-middle".into());
    top.scope_digest = "three".into();
    required.graphs.push(top);
    let mut absent = required.clone();
    absent.graphs.retain(|graph| graph.graph_id != 12);
    absent.graphs.last_mut().unwrap().parent = None;
    let own = Layer { base: Some(Revision("fork".into())), ..layer("own") };
    let stack = Ok(Lineage::Layers(vec![layer("main"), layer("work"), layer("top"), own.clone()]));
    let pair = Ok(Lineage::Layers(vec![layer("main"), own]));
    let main = ("common", "main", None, Some(("one", 3)));
    let middle = ("common", "work", Some("base"), Some(("two", 5)));
    for (name, snapshot, answer, expected) in [
        ("chain", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work"), layer("own")])), Some(vec![main, middle])),
        ("omit own", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work")])), Some(vec![main])),
        ("wrong parent", &state, Ok(Lineage::Layers(vec![layer("work"), layer("own")])), Some(vec![("required-common", "work", None, None)])),
        ("unnamed level", &state, Ok(Lineage::Layers(vec![Layer { branch: None, ..layer("main") }, layer("work"), layer("own")])), Some(vec![("required-common", "", None, None), ("required-common", "work", None, None)])),
        ("required middle exists", &required, stack.clone(), Some(vec![main, ("required-common", "work", Some("base"), None), ("common", "top", Some("required-middle"), Some(("three", 13)))])),
        ("required middle absent", &absent, stack, Some(vec![main, ("required-common", "work", Some("base"), None), ("common", "top", None, Some(("three", 13)))])),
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
        if name == "required middle exists" || name == "required middle absent" {
            assert_eq!(rows.as_ref().unwrap()[1].step.scope_digest, "37bfa24e084234c0577303cc56124d5d3cc2842a05774de098aa06d729e3560b", "{name}");
        }
    }
}
