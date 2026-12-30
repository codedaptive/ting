use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::layer_file::{LayerFileReads, ReferenceOverride};
use ::store::registry::Registry;
use ::store::Store;
use serde_json::json;

use crate::support::{git, write};
use crate::zit_graph_jobs::{graph, wait_graph, wait_layer, Driver, Fixture};

fn answers(store: &Store) -> Vec<String> {
    let kinds: Vec<_> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind))
        .chain([ReferenceKind::FunctionRef]).collect();
    let mut rows = Vec::new();
    for file in store.all_files().unwrap() {
        rows.push(format!("{:?}", (file.path.clone(), file.content_hash, file.language, file.size, file.node_count)));
        let nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<_> = nodes.iter().map(|node| node.id.as_str()).collect();
        rows.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        rows.extend(store.references_from_nodes(&ids, &kinds).unwrap().into_iter()
            .map(|reference| format!("{:?}", UnresolvedReference { row_id: None, ..reference })));
        rows.extend(nodes.into_iter().map(|mut node| {
            node.updated_at = 0;
            format!("{node:?}")
        }));
    }
    rows.push(format!("pending references: {}", store.counts().unwrap().pending_references));
    rows.sort();
    rows
}

#[derive(Debug, PartialEq, Eq)]
struct CallAnswer {
    root_callers: Vec<(String, String, u32)>,
    root_parked: Vec<(String, u32)>,
    root_edges: usize,
    layer_callers: Vec<(String, u32)>,
    layer_parked: Vec<(String, u32)>,
    layer_edges: Vec<(String, Option<u32>, Option<(String, String)>)>,
}

struct Observation {
    call: CallAnswer,
    overrides: Vec<ReferenceOverride>,
    answers: Vec<String>,
}

fn observe(root: &Store, layer: &Store) -> Observation {
    let callers = root.nodes_by_name("caller").unwrap();
    let ids: Vec<_> = callers.iter().map(|caller| caller.id.as_str()).collect();
    let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
    let parked = |store: &Store| store.references_from_nodes(&ids, &kinds).unwrap().into_iter()
        .filter(|reference| reference.reference_name == "foo")
        .map(|reference| (reference.from_node_id, reference.line)).collect();
    let edges = layer.edges_out_of(&ids, &[EdgeKind::Calls]).unwrap().into_iter().map(|edge| {
        let target = layer.node_by_id(&edge.target).unwrap().map(|node| (node.file_path, node.name));
        (edge.source, edge.line, target)
    }).collect();
    Observation {
        call: CallAnswer {
            root_callers: callers.iter().map(|caller| (caller.id.clone(), caller.file_path.clone(), caller.start_line)).collect(),
            root_parked: parked(root),
            root_edges: root.edges_out_of(&ids, &[EdgeKind::Calls]).unwrap().len(),
            layer_callers: layer.nodes_by_name("caller").unwrap().into_iter()
                .map(|caller| (caller.id, caller.start_line)).collect(),
            layer_parked: parked(layer),
            layer_edges: edges,
        },
        overrides: layer.reference_overrides().unwrap().into_iter()
            .filter(|entry| entry.hidden.reference_name == "foo").collect(),
        answers: answers(layer),
    }
}

fn expected_call(id: &str, line: u32) -> CallAnswer {
    CallAnswer {
        root_callers: vec![(id.into(), "src/caller.ts".into(), line)],
        root_parked: vec![(id.into(), line)],
        root_edges: 0,
        layer_callers: vec![(id.into(), line)],
        layer_parked: vec![],
        layer_edges: vec![(id.into(), Some(line), Some(("src/a.ts".into(), "foo".into())))],
    }
}

#[test]
fn zit_override_caller_shifts_below() {
    let mut f = Fixture::with_files("graph-override-caller-shifts", &[
        ("src/caller.ts", "export function caller() { foo(); }\n"),
        ("src/a.ts", "export function old() {}\n"),
    ], &[("src/a.ts", "export function foo() {}\n")], false);
    let root_path = f.zone.with_file_name("root");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let old_root = wait_graph(&f.state, &f.root_commit);
    let old_zone = wait_graph(&f.state, &f.zone_commit);
    assert_eq!(old_zone.parent, old_root.identity);
    let root = Store::open_graph_reader(&f.state, old_root.identity.as_deref().unwrap(), "main").unwrap();
    let before_layer = graph(&f.state, &old_zone).into_store();
    let before = observe(&root, &before_layer);
    drop(before_layer);
    drop(root);

    write(&root_path, "src/caller.ts", "\nexport function caller() { foo(); }\n");
    git(&root_path, &["add", "src/caller.ts"]);
    git(&root_path, &["commit", "-q", "-m", "shift caller"]);
    let root_commit = git(&root_path, &["rev-parse", "HEAD"]);
    git(&f.zone, &["rebase", "-q", "main"]);
    let zone_commit = git(&f.zone, &["rev-parse", "HEAD"]);
    let moved_zone = wait_graph(&f.state, &zone_commit);
    let moved_root = wait_graph(&f.state, &root_commit);
    assert_eq!(moved_zone.parent, moved_root.identity);
    let root = Store::open_graph_reader(&f.state, moved_root.identity.as_deref().unwrap(), "main").unwrap();
    let after = graph(&f.state, &moved_zone).into_store();
    let moved = observe(&root, &after);
    drop(after);
    drop(root);
    drop(driver);
    git(&f.requests[0], &["rebase", "-q", "zone"]);

    f.state = f._tree.root.join("fresh-state");
    assert!(!f.state.exists());
    assert!(!f.requests[0].join(".fresh-ccting").exists());
    let mut fresh = Driver::start(&f, 0);
    let reply = fresh.request("ensure", json!({"projectPath": f.requests[0], "folder": ".fresh-ccting"}));
    assert_eq!(reply["result"]["kind"], "building");
    wait_layer(&fresh, &f, &f.requests[0]);
    let fresh_root = wait_graph(&f.state, &root_commit);
    let fresh_zone = wait_graph(&f.state, &zone_commit);
    assert_eq!(fresh_zone.parent, fresh_root.identity);
    assert_eq!(fresh_zone.scope_digest, moved_zone.scope_digest);
    assert!(Registry::open(&f.state).unwrap().read().unwrap().graphs.iter()
        .all(|record| record.commit != f.zone_commit));
    let root = Store::open_graph_reader(&f.state, fresh_root.identity.as_deref().unwrap(), "main").unwrap();
    let control = graph(&f.state, &fresh_zone).into_store();
    let control = observe(&root, &control);

    let before_id = before.call.root_callers.first().map(|caller| caller.0.as_str()).unwrap_or("");
    let moved_id = moved.call.root_callers.first().map(|caller| caller.0.as_str()).unwrap_or("");
    let fresh_id = control.call.root_callers.first().map(|caller| caller.0.as_str()).unwrap_or("");
    assert_eq!(before.call, expected_call(before_id, 1), "before call answer");
    assert_eq!(moved.call, expected_call(moved_id, 2), "moved call answer");
    assert_eq!(control.call, expected_call(fresh_id, 2), "fresh call answer");
    assert_ne!(before_id, moved_id, "caller ID must change when its line shifts");
    if moved.answers != control.answers {
        let index = (0..moved.answers.len().max(control.answers.len()))
            .find(|&index| moved.answers.get(index) != control.answers.get(index)).unwrap();
        panic!("first differing full answer at {index}: moved actual={:?}, fresh expected={:?}; lengths moved={}, fresh={}",
            moved.answers.get(index), control.answers.get(index), moved.answers.len(), control.answers.len());
    }
    assert_eq!((before.overrides.len(), moved.overrides.len(), control.overrides.len()), (1, 1, 1),
        "foo overrides: before={:?}, moved={:?}, fresh={:?}", before.overrides, moved.overrides, control.overrides);
    for (observation, id, line) in [(&before, before_id, 1), (&moved, moved_id, 2), (&control, fresh_id, 2)] {
        assert_eq!((observation.overrides[0].hidden.from_node_id.as_str(), observation.overrides[0].hidden.line), (id, line));
        assert!(!observation.overrides[0].causes.is_empty());
    }
    assert_eq!(moved.overrides, control.overrides, "moved and fresh foo overrides differ");
}

mod catch_up_rebase;
