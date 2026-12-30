use super::status_fixture::{layer, state, StatusVcs};
use super::status_lineage_rows;
use ::repo_state::{Layer, Lineage, Revision, VcsError};
use ::store::identity::{graph_identity, GraphIdentityFields};
use ::store::registry::StoreState;
use ::store::schema::STORE_SCHEMA_VERSION;
use std::path::Path;

#[test]
fn status_lineage_rows_follow_current_pins_root_first_without_the_own_level() {
    let state = state();
    let mut beside = state.clone();
    beside.graphs[0].state = StoreState::Preparing;
    beside.own_layers[0].generations[1].pins.push("unpinned".into());
    let mut only = beside.clone();
    only.graphs.retain(|graph| graph.graph_id == 9);
    let mut preparing = state.clone();
    let mut pending = preparing.graphs[2].clone();
    pending.graph_id = 14;
    pending.identity = None;
    pending.state = StoreState::Preparing;
    preparing.graphs.push(pending);
    preparing.branches.push(::store::registry::BranchNewest {
        repository: "common".into(), branch: "main".into(), parent: None,
        scope_digest: "one".into(), identity: "base".into(),
    });
    let mut required = state.clone();
    required.own_layers[0].generations[1].pins = vec!["base".into(), "top".into()];
    let mut graph = required.graphs[1].clone();
    graph.graph_id = 12;
    graph.repository = ::repo_state::git_common_dir(&StatusVcs(Ok(Lineage::Flat)), Path::new("repo")).unwrap().to_string_lossy().into_owned();
    graph.commit = "fork".into();
    graph.scope_digest = "37bfa24e084234c0577303cc56124d5d3cc2842a05774de098aa06d729e3560b".into();
    let outside = ::repo_state::outside_inputs_digest(&StatusVcs(Ok(Lineage::Flat)), Path::new(&graph.repository));
    let mut fields = GraphIdentityFields {
        store_format: STORE_SCHEMA_VERSION,
        extraction_version: 28,
        repository: graph.repository.clone(),
        commit: graph.commit.clone(),
        scope_digest: graph.scope_digest.clone(),
        parent: graph.parent.clone(),
        outside_inputs_digest: outside.clone(),
    };
    let required_identity = graph_identity(&fields);
    graph.identity = Some(required_identity.clone());
    required.graphs.push(graph.clone());
    let key = ::builder::GraphKey {
        repository: graph.repository.clone(), commit: graph.commit.clone(),
        parent: graph.parent.clone(), scope_digest: graph.scope_digest.clone(),
    };
    assert_eq!(::builder::published_graph(&required, &key, &outside).map(|graph| graph.graph_id), Some(12));
    fields.outside_inputs_digest = "stale".into();
    graph.graph_id = 14;
    graph.identity = Some(graph_identity(&fields));
    let mut top = required.graphs[1].clone();
    top.graph_id = 13;
    top.identity = Some("top".into());
    top.branches = vec!["top".into()];
    top.parent = Some(required_identity.clone());
    top.scope_digest = "three".into();
    required.graphs.push(top);
    let mut preparing_required = required.clone();
    preparing_required.graphs.iter_mut().find(|graph| graph.graph_id == 12).unwrap().state = StoreState::Preparing;
    preparing_required.graphs.last_mut().unwrap().parent = None;
    let mut stale_beside = required.clone();
    stale_beside.graphs.push(graph.clone());
    let mut absent = required.clone();
    absent.graphs.retain(|graph| graph.graph_id != 12);
    absent.graphs.last_mut().unwrap().parent = None;
    let mut stale_only = absent.clone();
    stale_only.graphs.push(graph);
    let own = Layer { base: Some(Revision("fork".into())), ..layer("own") };
    let stack = Ok(Lineage::Layers(vec![layer("main"), layer("work"), layer("top"), own.clone()]));
    let pair = Ok(Lineage::Layers(vec![layer("main"), own]));
    let main = (Some("main"), None, Some("one"), Some("base"), None);
    let middle = (Some("work"), Some("base"), Some("two"), Some("middle"), None);
    let required_scope = Some("37bfa24e084234c0577303cc56124d5d3cc2842a05774de098aa06d729e3560b");
    for (name, snapshot, answer, expected) in [
        ("chain", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work"), layer("own")])), Some(vec![main, middle])),
        ("omit own", &state, Ok(Lineage::Layers(vec![layer("main"), layer("work")])), Some(vec![main])),
        ("wrong parent", &state, Ok(Lineage::Layers(vec![layer("work"), layer("own")])), Some(vec![(Some("work"), None, None, None, None)])),
        ("unnamed level", &state, Ok(Lineage::Layers(vec![Layer { branch: None, ..layer("main") }, layer("work"), layer("own")])), Some(vec![(None, None, None, None, None), (Some("work"), None, None, None, None)])),
        ("required middle exists", &required, stack.clone(), Some(vec![main, (Some("work"), Some("base"), required_scope, None, None), (Some("top"), Some(required_identity.as_str()), Some("three"), Some("top"), None)])),
        ("required middle preparing", &preparing_required, stack.clone(), Some(vec![main, (Some("work"), Some("base"), required_scope, None, Some(Some(required_identity.as_str()))), (Some("top"), None, Some("three"), Some("top"), None)])),
        ("required middle with newer stale outside inputs", &stale_beside, stack.clone(), Some(vec![main, (Some("work"), Some("base"), required_scope, None, None), (Some("top"), Some(required_identity.as_str()), Some("three"), Some("top"), None)])),
        ("required middle with only stale outside inputs", &stale_only, stack.clone(), Some(vec![main, (Some("work"), Some("base"), required_scope, None, None), (Some("top"), None, Some("three"), Some("top"), None)])),
        ("required middle absent", &absent, stack, Some(vec![main, (Some("work"), Some("base"), required_scope, None, None), (Some("top"), None, Some("three"), Some("top"), None)])),
        ("flat", &state, Ok(Lineage::Flat), Some(vec![])),
        ("unborn", &state, Err(VcsError::Failed("no commit".into())), Some(vec![])),
        ("failed", &state, Err(VcsError::Unavailable), None),
        ("preparing only", &only, pair.clone(), Some(vec![(Some("main"), None, required_scope, None, None)])),
        ("preparing beside published", &beside, pair.clone(), Some(vec![main])),
        ("preparing without identity", &preparing, pair, Some(vec![(Some("main"), None, Some("one"), Some("base"), Some(None))])),
    ] {
        let rows = status_lineage_rows(&StatusVcs(answer), snapshot, Path::new("repo"), Some(".data"));
        let actual = rows.as_ref().map(|rows| {
            rows.iter().map(|row| (
                row.branch.as_deref(),
                row.parent.as_deref(),
                row.scope_digest.as_deref(),
                row.pinned.as_ref().and_then(|pin| pin.identity.as_deref()),
                row.in_progress.as_ref().map(|graph| graph.identity.as_deref()),
            )).collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{name}");
        if name == "preparing without identity" {
            assert_eq!(rows.as_ref().unwrap()[0].newest.as_ref().unwrap().identity.as_deref(), Some("base"));
        }
    }
}
