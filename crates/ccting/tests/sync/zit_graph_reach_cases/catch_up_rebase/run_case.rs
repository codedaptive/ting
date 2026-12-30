use std::path::Path;

use ::store::registry::Registry;
use ::store::Store;
use serde_json::json;

use crate::support::git;
use crate::zit_graph_jobs::{graph, wait_graph, wait_layer, Driver, Fixture};

pub(super) fn run_case(
    name: &str,
    initial: &[(&str, &str)],
    own: &[(&str, &str)],
    move_parent: impl FnOnce(&Path),
    before: impl FnOnce(&Store, &Store),
    after: impl Fn(&Store, &Store),
) {
    run_case_with_zone_setup(name, initial, own, None, move_parent, before, after);
}

fn commit_changes(path: &Path, message: &str) -> String {
    git(path, &["add", "-A"]);
    git(path, &["commit", "-q", "-m", message]);
    git(path, &["rev-parse", "HEAD"])
}

pub(super) fn run_case_with_zone_setup(
    name: &str,
    initial: &[(&str, &str)],
    own: &[(&str, &str)],
    setup_zone: Option<fn(&Path)>,
    move_parent: impl FnOnce(&Path),
    before: impl FnOnce(&Store, &Store),
    after: impl Fn(&Store, &Store),
) {
    let mut f = Fixture::with_files(name, initial, own, false);
    if let Some(setup) = setup_zone {
        setup(&f.zone);
        f.zone_commit = commit_changes(&f.zone, "prepare zone");
        for request in &f.requests {
            git(request, &["rebase", "-q", "zone"]);
        }
    }
    let root_path = f.zone.with_file_name("root");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let old_root = wait_graph(&f.state, &f.root_commit);
    let old_zone = wait_graph(&f.state, &f.zone_commit);
    assert_eq!(old_zone.parent, old_root.identity);
    let root = Store::open_graph_reader(&f.state, old_root.identity.as_deref().unwrap(), "main").unwrap();
    let layer = graph(&f.state, &old_zone).into_store();
    before(&root, &layer);
    drop(layer);
    drop(root);

    move_parent(&root_path);
    let root_commit = commit_changes(&root_path, "move parent");
    git(&f.zone, &["rebase", "-q", "main"]);
    let zone_commit = git(&f.zone, &["rev-parse", "HEAD"]);
    assert_ne!(root_commit, f.root_commit, "parent commit did not move");
    assert_ne!(zone_commit, f.zone_commit, "child commit did not move");
    let moved_zone = wait_graph(&f.state, &zone_commit);
    let moved_root = wait_graph(&f.state, &root_commit);
    assert_eq!(moved_zone.parent, moved_root.identity);
    let moved_root_store = Store::open_graph_reader(&f.state, moved_root.identity.as_deref().unwrap(), "main").unwrap();
    let moved_layer = graph(&f.state, &moved_zone).into_store();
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
    assert_eq!(fresh_root.scope_digest, moved_root.scope_digest);
    assert_eq!(fresh_zone.scope_digest, moved_zone.scope_digest);
    assert!(Registry::open(&f.state).unwrap().read().unwrap().graphs.iter()
        .all(|record| record.commit != f.root_commit && record.commit != f.zone_commit));
    let fresh_root_store = Store::open_graph_reader(&f.state, fresh_root.identity.as_deref().unwrap(), "main").unwrap();
    let fresh_layer = graph(&f.state, &fresh_zone).into_store();
    compare(name, "root", &moved_root_store, &fresh_root_store);
    compare(name, "layer", &moved_layer, &fresh_layer);
    after(&moved_root_store, &moved_layer);
    after(&fresh_root_store, &fresh_layer);
}

fn compare(name: &str, layer: &str, moved: &Store, fresh: &Store) {
    let moved = super::super::answers(moved);
    let fresh = super::super::answers(fresh);
    if moved != fresh {
        let index = (0..moved.len().max(fresh.len()))
            .find(|&index| moved.get(index) != fresh.get(index)).unwrap();
        panic!("{}:{} {name} {layer}: first differing full answer at {index}: moved actual={:?}, fresh expected={:?}; lengths moved={}, fresh={}",
            file!(), line!(), moved.get(index), fresh.get(index), moved.len(), fresh.len());
    }
}
