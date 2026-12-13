//! Opening indexed projects over an explicit base stack from a request's index folder.

use std::path::Path;

use ::graph_reader::GraphReader;
use ::shared::NodeKind;
use ::shared::test_support::TempDir;
use ::store::location::database_path_in;
use ::store::{LayeredStore, Store, StoreBatch};
use ::tool_support::project::{open_indexed_project_over_in, with_indexed_project, IndexedProject};

use crate::project::{file, node};
use super::tool_support_open_indexed_project_in::NAME;

fn base(root: &Path, folder: Option<&str>, name: &str) {
    let store = Store::open_writer(&database_path_in(root, folder)).unwrap();
    let nodes = [node(name, NodeKind::Function, name, "base.rs", 1)];
    store.finish_index_job(&StoreBatch { nodes: &nodes, files: &[file("base.rs")], ..StoreBatch::default() }, &[], 0).unwrap();
    store.close().unwrap();
}

fn layer(top: &Path, bottom: &Path, folder: Option<&str>, name: &str) {
    let store = LayeredStore::create(
        &database_path_in(top, folder),
        Box::new(Store::open_reader(&database_path_in(bottom, folder)).unwrap()),
    ).unwrap();
    let nodes = [node(name, NodeKind::Function, name, "top.rs", 1)];
    store.finish_index_job(&StoreBatch { nodes: &nodes, files: &[file("top.rs")], ..StoreBatch::default() }, &[], 0).unwrap();
}

fn zit_open_overlay_in_selects_every_layer_and_plain_index() {
    let root = TempDir::new("open-overlay-in");
    let top = root.join("top");
    let bottom = root.join("base");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&bottom).unwrap();
    base(&bottom, None, "DefaultBase");
    base(&bottom, Some(NAME), "NamedBase");
    layer(&top, &bottom, None, "DefaultTop");
    layer(&top, &bottom, Some(NAME), "NamedTop");
    for (folder, present, absent) in [
        (None, ["DefaultBase", "DefaultTop"], ["NamedBase", "NamedTop"]),
        (Some(NAME), ["NamedBase", "NamedTop"], ["DefaultBase", "DefaultTop"]),
    ] {
        let project = IndexedProject::open_overlay_in(&top, &[bottom.clone()], folder).unwrap();
        for name in present { assert_eq!(project.graph().nodes_by_name(name).len(), 1, "{name}"); }
        for name in absent { assert!(project.graph().nodes_by_name(name).is_empty(), "{name}"); }
        let plain = IndexedProject::open_overlay_in(&bottom, &[], folder).unwrap();
        assert_eq!(plain.graph().nodes_by_name(present[0]).len(), 1);
    }
    std::fs::remove_dir_all(bottom.join(NAME)).unwrap();
    let Err(error) = IndexedProject::open_overlay_in(&top, &[bottom.clone()], Some(NAME)) else {
        panic!("opened a missing named base");
    };
    assert!(error.starts_with("Could not open the Ting database"), "{error}");
    assert!(error.contains(&bottom.join(NAME).join(::store::location::DATABASE_FILENAME).display().to_string()), "{error}");
}

fn zit_open_indexed_project_over_in_returns_handle_and_refuses_missing_named_base() {
    let root = TempDir::new("open-over-in-handle");
    let top = root.join("top");
    let bottom = root.join("base");
    std::fs::create_dir(&top).unwrap();
    std::fs::create_dir(&bottom).unwrap();
    base(&bottom, None, "DefaultBase");
    base(&bottom, Some(NAME), "NamedBase");
    layer(&top, &bottom, Some(NAME), "NamedTop");
    let handle = open_indexed_project_over_in(&top, &[bottom.clone()], Some(NAME)).unwrap();
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("NamedBase").len()), Some(1));
    assert_eq!(with_indexed_project(handle.as_ref(), |p| p.graph().nodes_by_name("NamedTop").len()), Some(1));
    let plain = open_indexed_project_over_in(&bottom, &[], Some(NAME)).unwrap();
    assert_eq!(with_indexed_project(plain.as_ref(), |p| p.graph().nodes_by_name("NamedBase").len()), Some(1));
    drop(plain);
    drop(handle);
    std::fs::remove_dir_all(bottom.join(NAME)).unwrap();
    let Err(error) = ::tool_support::project::open_indexed_project_over_in::open_indexed_project_over_in(&top, &[bottom.clone()], Some(NAME)) else {
        panic!("opened a missing named base");
    };
    assert!(error.starts_with("Could not open the Ting database"), "{error}");
    assert!(error.contains(&bottom.join(NAME).join(::store::location::DATABASE_FILENAME).display().to_string()), "{error}");
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    scenarios!(cases;
        zit_open_overlay_in_selects_every_layer_and_plain_index,
        zit_open_indexed_project_over_in_returns_handle_and_refuses_missing_named_base,
    );
}
