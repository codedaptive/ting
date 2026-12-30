// codechi:test zit
use std::path::Path;
use std::sync::Arc;

use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::location::{graph_file_path, own_generation_file_path};
use store::registry::{OwnLayerKey, PreparingGraph, Registry, StoreState};
use store::{LayerOrigin, LayeredStore, OverlayBase, StackLayer, StackOpen, StateRead, Store, StoreBatch, StoreError};

use crate::temp_dir::TempDir;

fn fields(commit: &str, parent: Option<String>) -> GraphIdentityFields {
    GraphIdentityFields {
        store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(),
        commit: commit.into(), scope_digest: "scope".into(), parent,
        outside_inputs_digest: "outside".into(),
    }
}

fn own_record(key: &OwnLayerKey, generation: u64) -> IdentityRecord {
    IdentityRecord::Own {
        generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation },
        inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
        layers_below: vec![],
    }
}

fn register_graph(registry: &Registry, fields: &GraphIdentityFields, branch: &str) -> i64 {
    let (graph, _) = registry.prepare_graph(&PreparingGraph {
        repository: fields.repository.clone(), branch: branch.into(), commit: fields.commit.clone(),
        parent: fields.parent.clone(), scope_digest: fields.scope_digest.clone(),
    }).unwrap();
    registry.set_graph_state(graph, StoreState::Published, Some(&graph_identity(fields))).unwrap();
    graph
}

fn write_graph(path: &Path, fields: &GraphIdentityFields, base: Option<Arc<dyn OverlayBase>>) -> Arc<dyn OverlayBase> {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let record = IdentityRecord::Graph(fields.clone());
    match base {
        Some(base) => {
            let layer = LayeredStore::create(path, base).unwrap();
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            Arc::new(layer)
        }
        None => {
            let store = Store::open_writer(path).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            Arc::new(store)
        }
    }
}

fn origins(stack: &dyn OverlayBase) -> Vec<Option<LayerOrigin>> {
    stack.layer_stamps().unwrap().into_iter().map(|(_, state, _)| state.origin).collect()
}

#[test]
fn open_stack() {
    for how in [StackOpen::Reader, StackOpen::Status] {
        let dir = TempDir::new("typed-stack");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let mut parent = None;
        let mut base = None;
        let mut ids = Vec::new();
        for commit in ["first", "second", "third"] {
            let fields = fields(commit, parent.clone());
            let id = graph_identity(&fields);
            base = Some(write_graph(&graph_file_path(&state, &id), &fields, base));
            parent = Some(id.clone());
            ids.push(id);
        }
        let key = OwnLayerKey { folder: dir.join("repo").to_str().unwrap().into(), index_folder: ".ccting".into() };
        let path = own_generation_file_path(&Path::new(&key.folder).join(&key.index_folder), 7);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let layer = LayeredStore::create(&path, base.unwrap()).unwrap();
        layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &own_record(&key, 7), 1).unwrap();
        drop(layer);
        let layers = [
            StackLayer::Own { key, generation: 7 },
            StackLayer::Graph { identity: ids[2].clone(), branch: "tip".into() },
            StackLayer::Graph { identity: ids[1].clone(), branch: "middle".into() },
            StackLayer::Graph { identity: ids[0].clone(), branch: "root".into() },
        ];
        let stack = registry.open_stack(&layers, how).unwrap();
        assert_eq!(origins(&*stack), vec![
            Some(LayerOrigin::Own { generation: 7 }),
            Some(LayerOrigin::Graph { branch: "tip".into(), identity: ids[2].clone() }),
            Some(LayerOrigin::Graph { branch: "middle".into(), identity: ids[1].clone() }),
            Some(LayerOrigin::Graph { branch: "root".into(), identity: ids[0].clone() }),
        ], "{how:?}");
    }
}

#[test]
fn wrong_caller_identity() {
    for case in ["graph non-hex", "own generation", "own raw folder"] {
        let dir = TempDir::new("stack-caller-identity");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        if case.starts_with("graph") {
            let fields = fields("real", None);
            let id = graph_identity(&fields);
            let source = graph_file_path(&state, &id);
            drop(write_graph(&source, &fields, None));
            let wrong = "wrong".to_string();
            let path = graph_file_path(&state, &wrong);
            std::fs::copy(&source, &path).unwrap();
            let result = registry.open_stack(&[StackLayer::Graph { identity: wrong.clone(), branch: "main".into() }], StackOpen::Reader);
            assert!(matches!(result, Err(StoreError::IncompatibleStore { path: p, expected, found: Some(found) }) if p == path && expected == wrong && found == id), "{case}");
            assert!(matches!(Store::open_registered_graph_reader(&registry, &wrong), Err(StoreError::IncompatibleStore { path: p, expected, found: Some(found) }) if p == path && expected == wrong && found == id), "{case}: direct");
        } else {
            let folder = dir.join("repo");
            let raw_folder = if case == "own raw folder" { format!("{}/", folder.display()) } else { folder.to_str().unwrap().to_string() };
            let key = OwnLayerKey { folder: raw_folder, index_folder: ".ccting".into() };
            let index = Path::new(&key.folder).join(&key.index_folder);
            std::fs::create_dir_all(&index).unwrap();
            let written_generation = if case == "own generation" { 3 } else { 4 };
            let source = own_generation_file_path(&index, written_generation);
            let store = Store::open_writer(&source).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &own_record(&key, written_generation), 1).unwrap();
            drop(store);
            let path = own_generation_file_path(&index, 4);
            if case == "own generation" { std::fs::copy(&source, &path).unwrap(); }
            let result = registry.open_stack(&[StackLayer::Own { key, generation: 4 }], StackOpen::Reader);
            if case == "own generation" {
                assert!(matches!(result, Err(StoreError::IncompatibleStore { path: p, .. }) if p == path), "{case}");
            } else {
                assert_eq!(origins(&*result.unwrap()), vec![Some(LayerOrigin::Own { generation: 4 })], "{case}");
            }
        }
    }
}

#[test]
fn graph_origin_from_chain() {
    for case in ["shared graph, two folders", "graph reader"] {
        let dir = TempDir::new("graph-chain-origin");
        let fields = fields("commit", None);
        let id = graph_identity(&fields);
        if case == "shared graph, two folders" {
            let state = dir.join("state");
            let registry = Registry::open_rebuilding(&state, 100).unwrap();
            let base = write_graph(&graph_file_path(&state, &id), &fields, None);
            for (folder, branch, expected_branch) in [("folder-a", "main", "main"), ("folder-b", "release", "release")] {
                let key = OwnLayerKey { folder: dir.join(folder).to_str().unwrap().into(), index_folder: ".ccting".into() };
                let path = own_generation_file_path(&Path::new(&key.folder).join(&key.index_folder), 7);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                let own = LayeredStore::create(&path, base.clone()).unwrap();
                own.finish_index_job_recording(&StoreBatch::default(), &[], &[], &own_record(&key, 7), 1).unwrap();
                drop(own);
                let stack = registry.open_stack(&[
                    StackLayer::Own { key, generation: 7 },
                    StackLayer::Graph { identity: id.clone(), branch: branch.into() },
                ], StackOpen::Reader).unwrap();
                assert_eq!(origins(&*stack)[1], Some(LayerOrigin::Graph { branch: expected_branch.into(), identity: id.clone() }), "{case}: {folder}");
            }
        } else {
            for overlay in [false, true] {
                let state = dir.join(if overlay { "overlay-state" } else { "root-state" });
                let registry = Registry::open_rebuilding(&state, 100).unwrap();
                let base: Option<Arc<dyn OverlayBase>> = if overlay {
                    Some(Arc::new(Store::open_writer(&dir.index()).unwrap()))
                } else { None };
                drop(write_graph(&graph_file_path(&state, &id), &fields, base));
                register_graph(&registry, &fields, "release");
                let read = if overlay {
                    let base: Arc<dyn OverlayBase> = Arc::new(Store::open_reader(&dir.index()).unwrap());
                    LayeredStore::open_registered_graph_reader(&registry, &id, base).unwrap().read_one_state(|_| Ok(())).unwrap()
                } else {
                    Store::open_registered_graph_reader(&registry, &id).unwrap().read_one_state(|_| Ok(())).unwrap()
                };
                let StateRead::Read { states, .. } = read else { panic!("{case}, overlay {overlay}: unsettled") };
                assert_eq!(states[0].origin, None, "{case}, overlay {overlay}");
            }
        }
    }
}
