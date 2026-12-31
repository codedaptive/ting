// codechi:test zit
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::location::{graph_file_path, own_generation_file_path};
use store::registry::{LeaseHolder, LeaseRecord, LeasedStore, OwnLayerKey, PreparingGraph, Registry, StoreState};
use store::{LayerOrigin, LayeredStore, OverlayBase, StackOpen, StateRead, Store, StoreBatch, ViewOpen};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

fn fields(commit: &str, parent: Option<String>) -> GraphIdentityFields {
    GraphIdentityFields {
        store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(),
        commit: commit.into(), scope_digest: "scope".into(), parent,
        outside_inputs_digest: "outside".into(),
    }
}

fn write_graph(path: &Path, fields: &GraphIdentityFields, base: Option<Arc<dyn OverlayBase>>, paths: &[&str]) -> Arc<dyn OverlayBase> {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let files = paths.iter().map(|path| file(path, &fields.commit)).collect::<Vec<_>>();
    let nodes = paths.iter().map(|path| node(&format!("{}-{path}", fields.commit), &fields.commit, path, 1)).collect::<Vec<_>>();
    let batch = StoreBatch { files: &files, nodes: &nodes, ..Default::default() };
    let record = IdentityRecord::Graph(fields.clone());
    match base {
        Some(base) => {
            let layer = LayeredStore::create(path, base).unwrap();
            layer.finish_index_job_recording(&batch, &[], &[], &record, 1).unwrap();
            Arc::new(layer)
        }
        None => {
            let store = Store::open_writer(path).unwrap();
            store.finish_index_job_recording(&batch, &[], &[], &record, 1).unwrap();
            Arc::new(store)
        }
    }
}

#[test]
fn open_view() {
    for (case, chain_len, current) in [("four levels", 3, true), ("chain mismatch", 2, true), ("no current", 3, false)] {
        for how in [StackOpen::Reader, StackOpen::Status] {
            let dir = TempDir::new(case);
            let state = dir.join("state");
            let registry = Arc::new(Registry::open_rebuilding(&state, 100).unwrap());
            let key = OwnLayerKey { folder: dir.join("repo").to_str().unwrap().into(), index_folder: ".ccting".into() };
            let holder = LeaseHolder { pid: 12, started_at: 34 };
            let mut parent = None;
            let mut base = None;
            let mut ids = Vec::new();
            for (commit, branch, paths) in [
                ("first", "root", &["a.rs", "b.rs", "e.rs"][..]),
                ("second", "middle", &["b.rs", "c.rs"][..]),
                ("third", "tip", &["d.rs"][..]),
            ] {
                let fields = fields(commit, parent.clone());
                let id = graph_identity(&fields);
                base = Some(write_graph(&graph_file_path(&state, &id), &fields, base, paths));
                let (graph, _) = registry.prepare_graph(&PreparingGraph {
                    repository: fields.repository.clone(), branch: branch.into(), commit: fields.commit.clone(),
                    parent: fields.parent.clone(), scope_digest: fields.scope_digest.clone(),
                }).unwrap();
                registry.set_graph_state(graph, StoreState::Published, Some(&id)).unwrap();
                parent = Some(id.clone());
                ids.push(id);
            }
            if current {
                let pins = vec![ids[2].clone(), ids[1].clone(), ids[0].clone()];
                let generation = registry.prepare_own_generation(&key, &pins).unwrap();
                assert_eq!(generation, 1, "{case} {how:?}: fixture generation");
                let path = own_generation_file_path(&Path::new(&key.folder).join(&key.index_folder), generation);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                let layer = LayeredStore::create(&path, base.take().unwrap()).unwrap();
                let record = IdentityRecord::Own {
                    generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation },
                    inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
                    layers_below: vec![],
                };
                layer.finish_index_job_recording(&StoreBatch {
                    files: &[file("a.rs", "own")], nodes: &[node("own-a", "own-a", "a.rs", 1)], ..Default::default()
                }, &[], &[], &record, 1).unwrap();
                drop(layer);
                registry.set_generation_state(&key, generation, StoreState::Published).unwrap();
                registry.set_current_generation(&key, Some(generation)).unwrap();
            }
            drop(base);
            let chain = ["tip".to_string(), "middle".to_string(), "root".to_string()];
            let result = registry.open_view(&key, &holder, &chain[..chain_len], how).unwrap();
            match case {
                "four levels" => {
                    let ViewOpen::Opened(view) = result else { panic!("{case} {how:?}: expected opened") };
                    let origins = view.stack().layer_stamps().unwrap().into_iter().map(|(_, state, _)| state.origin).collect::<Vec<_>>();
                    assert_eq!(origins, vec![
                        Some(LayerOrigin::Own { generation: 1 }),
                        Some(LayerOrigin::Graph { branch: "tip".into(), identity: ids[2].clone() }),
                        Some(LayerOrigin::Graph { branch: "middle".into(), identity: ids[1].clone() }),
                        Some(LayerOrigin::Graph { branch: "root".into(), identity: ids[0].clone() }),
                    ], "{case} {how:?}: origins");
                    let StateRead::Read { value, .. } = view.held_paths().unwrap() else { panic!("{case} {how:?}: unsettled paths") };
                    let expected: Vec<BTreeSet<String>> = vec![
                        ["a.rs".into()].into_iter().collect(),
                        ["d.rs".into()].into_iter().collect(),
                        ["b.rs".into(), "c.rs".into()].into_iter().collect(),
                        ["e.rs".into()].into_iter().collect(),
                    ];
                    assert_eq!(value, expected, "{case} {how:?}: held paths");
                    let view_id = view.view().view_id;
                    assert_eq!(registry.read().unwrap().leases, vec![
                        LeaseRecord { view_id, holder: holder.clone(), store: LeasedStore::Generation { key: key.clone(), generation: 1 } },
                        LeaseRecord { view_id, holder: holder.clone(), store: LeasedStore::Graph(ids[2].clone()) },
                        LeaseRecord { view_id, holder: holder.clone(), store: LeasedStore::Graph(ids[1].clone()) },
                        LeaseRecord { view_id, holder: holder.clone(), store: LeasedStore::Graph(ids[0].clone()) },
                    ], "{case} {how:?}: leases");
                    drop(view);
                }
                "chain mismatch" => assert!(matches!(result, ViewOpen::ChainMismatch { pins: 3, chain: 2 }), "{case} {how:?}: mismatch"),
                _ => assert!(matches!(result, ViewOpen::NoCurrentGeneration), "{case} {how:?}: no current generation"),
            }
            assert!(registry.read().unwrap().leases.is_empty(), "{case} {how:?}: no leases after result");
        }
    }
}
