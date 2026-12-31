// codechi:test zit
use ::index::{FrameworkChanges, IndexStatusFacts, RESOLVER_FRAMEWORKS_AT_INDEX_KEY};
use ::store::registry::{Registry, StoreState};
use ::store::Store;
use serde_json::json;

use crate::builder_process_support::wait_for;
use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

fn build_layer(root_has_swiftui: bool) -> (IndexStatusFacts, Vec<String>) {
    let tree = temp_tree("lf");
    let outer = tree.root.join("outer");
    write(&outer, "kept/keep.txt", "kept\n");
    write(&outer, "left/out.txt", "left\n");
    git(&outer, &["init", "-q", "-b", "main"]);
    git(&outer, &["add", "."]);
    git(&outer, &["commit", "-q", "-m", "outer"]);
    git(&outer, &["sparse-checkout", "set", "--cone", "kept"]);
    let state = outer.join("state");

    let root = tree.root.join("root");
    write(&root, "Sources/App/C.swift", "import UIKit\nclass C {}\n");
    if root_has_swiftui {
        write(&root, "Sources/App/V.swift", "import SwiftUI\nstruct V {}\n");
    }
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "root"]);
    let commit = git(&root, &["rev-parse", "HEAD"]);
    let layer = tree.root.join("layer");
    git(&root, &["worktree", "add", "-q", "-b", "layer", layer.to_str().unwrap(), "main"]);
    git(&root, &["config", "branch.layer.ccvcslibparent", "main"]);
    if !root_has_swiftui {
        write(&layer, "Sources/App/V.swift", "import SwiftUI\nstruct V {}\n");
        git(&layer, &["add", "Sources/App/V.swift"]);
        git(&layer, &["commit", "-q", "-m", "add SwiftUI"]);
    }

    let (mut wire, jobs, _service) = in_process(&state);
    let reply = wire.request("ensure", json!({"projectPath": layer}));
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["kind"], "building", "{reply}");
    assert!(jobs.wait_ended_ok("open", layer.to_str().unwrap()), "{:?}", jobs.all());
    assert!(wait_for(|| Registry::open(&state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.is_empty())));

    let registry = Registry::open(&state).unwrap().read().unwrap();
    let root_graph = registry.graphs.iter().find(|graph|
        graph.commit == commit && graph.state == StoreState::Published
    ).unwrap();
    let graph = Store::open_graph_reader(&state, root_graph.identity.as_deref().unwrap(), "main").unwrap();
    let stamp = graph.metadata(RESOLVER_FRAMEWORKS_AT_INDEX_KEY).unwrap().unwrap();
    let frameworks = serde_json::from_str(&stamp).unwrap();
    let reader = ::builder::open_own_layer(&state, &layer, None).unwrap().unwrap();
    let facts = ::index::read_index_status_facts(&reader, &layer).unwrap();
    (facts, frameworks)
}

#[test]
fn zit_layered_frameworks_match_root_graph() {
    let mut failed = Vec::new();
    for (name, root_has_swiftui, expected) in [
        ("matching frameworks", true, None),
        ("SwiftUI added on layer", false, Some(FrameworkChanges {
            added: vec!["swiftui".into()], removed: vec![],
        })),
    ] {
        if std::panic::catch_unwind(|| {
            let (facts, stamp) = build_layer(root_has_swiftui);
            assert_eq!(facts.frameworks_changed, expected, "{name}: root framework stamp {stamp:?}");
            assert_eq!(facts.reindex_recommended, !root_has_swiftui, "{name}: {facts:?}; root framework stamp {stamp:?}");
            if root_has_swiftui {
                assert_eq!(stamp, vec!["swiftui", "uikit"], "{name}: root framework stamp {stamp:?}");
            }
        }).is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
