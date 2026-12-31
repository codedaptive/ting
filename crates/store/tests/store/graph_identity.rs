// codechi:test zit
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
use store::layer_file::{LayerBelow, LayerFileReads};
use store::location::{graph_file_path, own_generation_file_path, preparing_graph_file_path};
use store::registry::Registry;
use store::{LayerOrigin, LayeredStore, StateRead, Store, StoreBatch, StoreError};

use crate::temp_dir::TempDir;

pub(super) fn relabel_fixture(
    dir: &TempDir,
    pinned: usize,
    graph_root: bool,
) -> (Vec<String>, Vec<std::path::PathBuf>, Vec<std::sync::Arc<dyn store::OverlayBase>>, LayeredStore) {
    use std::sync::Arc;

    let state = dir.join("state");
    std::fs::create_dir_all(state.join("graphs")).unwrap();
    let mut ids = Vec::new();
    let mut paths = Vec::new();
    let mut writer: Option<Arc<dyn store::OverlayBase>> = None;
    for index in 0..=pinned {
        let f = GraphIdentityFields { commit: format!("commit-{index}"), ..fields() };
        let id = graph_identity(&f);
        let path = graph_file_path(&state, &id);
        let record = IdentityRecord::Graph(f);
        writer = Some(match writer {
            None => {
                let graph = Store::open_writer(&path).unwrap();
                graph.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
                Arc::new(graph)
            }
            Some(base) => {
                let graph = LayeredStore::create(&path, base).unwrap();
                graph.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
                Arc::new(graph)
            }
        });
        ids.push(id);
        paths.push(path);
    }
    drop(writer);
    for path in &paths {
        rusqlite::Connection::open(path).unwrap().execute_batch("PRAGMA journal_mode=DELETE").unwrap();
    }
    let root = if graph_root {
        Store::open_status_graph_reader(&state, &ids[0], "old-0").unwrap()
    } else {
        Store::open_status_reader(&paths[0]).unwrap()
    };
    let mut layers: Vec<Arc<dyn store::OverlayBase>> = vec![Arc::new(root)];
    for index in 1..pinned {
        layers.push(Arc::new(LayeredStore::open_status_graph_reader(
            &state, &ids[index], &format!("old-{index}"), Arc::clone(&layers[index - 1]),
        ).unwrap()));
    }
    let own = LayeredStore::open_status_graph_reader(
        &state, &ids[pinned], "own", Arc::clone(&layers[pinned - 1]),
    ).unwrap();
    (ids, paths, layers, own)
}

pub(super) fn relabel_origins(view: &LayeredStore) -> Vec<Option<LayerOrigin>> {
    let StateRead::Read { states, .. } = view.read_one_state(|_| Ok(())).unwrap() else { panic!("unsettled stack") };
    states.into_iter().map(|state| state.origin).collect()
}

fn fields() -> GraphIdentityFields {
    GraphIdentityFields {
        store_format: 16, extraction_version: 28, repository: "repo".into(),
        commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()),
        outside_inputs_digest: "outside".into(),
    }
}

#[test]
fn relabel_updates_pinned_origins_and_rejects_wrong_lengths() {
    for (pinned, supplied, graph_root) in [(2, 2, true), (3, 3, true), (2, 1, true), (2, 3, true), (3, 2, true), (3, 4, true), (3, 3, false)] {
        let dir = TempDir::new("relabel-chain");
        let (ids, paths, layers, view) = relabel_fixture(&dir, pinned, graph_root);
        let observer = LayeredStore::open_status_graph_reader(
            &dir.join("state"), &ids[pinned], "own", std::sync::Arc::clone(&layers[pinned - 1]),
        ).unwrap();
        let branches: Vec<String> = (0..supplied).map(|i| format!("new-{i}")).collect();
        let expected = |changed: bool| -> Vec<_> {
            (0..=pinned).rev().map(|i| {
                if i == 0 && !graph_root { return None; }
                Some(LayerOrigin::Graph {
                    branch: if i == pinned { "own".into() } else if changed { format!("new-{i}") } else { format!("old-{i}") },
                    identity: ids[i].clone(),
                })
            }).collect()
        };
        assert_eq!(relabel_origins(&observer), expected(false), "pinned={pinned}, supplied={supplied}");
        if supplied == pinned {
            let relabeled = view.relabel(branches).unwrap();
            assert_eq!(relabel_origins(&relabeled), expected(true), "pinned={pinned}");
            assert_eq!(relabel_origins(&observer), expected(true), "shared pinned={pinned}");
        } else {
            assert!(matches!(view.relabel(branches), Err(StoreError::Unreadable { path, reason })
                if path == paths[pinned] && reason == format!("{supplied} branches for {pinned} pinned layers")),
                "pinned={pinned}, supplied={supplied}");
            assert_eq!(relabel_origins(&observer), expected(false), "pinned={pinned}, supplied={supplied}");
        }
    }
}

#[test]
fn graph_identity_framing_and_fields() {
    let base = fields();
    let id = graph_identity(&base);
    assert_eq!(id, "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c");
    assert_eq!(graph_identity(&base), id);
    let mut cases = Vec::new();
    let mut v = base.clone(); v.store_format = 17; cases.push(v);
    let mut v = base.clone(); v.extraction_version = 29; cases.push(v);
    let mut v = base.clone(); v.repository = "other".into(); cases.push(v);
    let mut v = base.clone(); v.commit = "other".into(); cases.push(v);
    let mut v = base.clone(); v.scope_digest = "other".into(); cases.push(v);
    let mut v = base.clone(); v.parent = None; cases.push(v);
    let mut v = base.clone(); v.outside_inputs_digest = "other".into(); cases.push(v);
    let mut v = base.clone(); v.repository = base.commit.clone(); v.commit = base.repository.clone(); cases.push(v);
    for (row, value) in cases.iter().enumerate() {
        assert_ne!(graph_identity(value), id, "case {row}");
    }
    let mut a = base.clone(); a.repository = "ab".into(); a.commit = "c".into();
    let mut b = base; b.repository = "a".into(); b.commit = "bc".into();
    assert_ne!(graph_identity(&a), graph_identity(&b));
}

#[test]
fn graph_record_and_reopen_plain_and_overlay() {
    for mode in ["plain", "overlay", "direct"] {
        let overlay = mode != "plain";
        let dir = TempDir::new("graph-record");
        let f = fields();
        let id = graph_identity(&f);
        let path = graph_file_path(&dir.join("state"), &id);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let record = IdentityRecord::Graph(f.clone());
        let (store, first) = if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
            if mode == "direct" {
                let (_, first) = layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
                assert_eq!(LayerFileReads::layer_identity(&layer).unwrap().recorded, Some(RecordedIdentity::Graph { identity: id.clone(), fields: f.clone() }));
                (layer.into_store(), first)
            } else {
                let store = layer.into_store();
                let (_, first) = store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
                (store, first)
            }
        } else {
            let store = Store::open_writer(&path).unwrap();
            let (_, first) = store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            (store, first)
        };
        let (_, second) = store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 2).unwrap();
        assert_eq!(second, first + 1);
        let count: i64 = rusqlite::Connection::open(&path).unwrap().query_row("SELECT COUNT(*) FROM graph_identity", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1);
        let expected = Some(RecordedIdentity::Graph { identity: id.clone(), fields: f.clone() });
        assert_eq!(store.recorded_identity().unwrap(), expected);
        if overlay { assert_eq!(LayerFileReads::layer_identity(&store).unwrap().recorded, expected); }
        drop(store);
        if overlay {
            let base = Store::open_reader(&dir.index()).unwrap();
            assert_eq!(LayerFileReads::layer_identity(&LayeredStore::open_reader(&path, Box::new(base)).unwrap()).unwrap().recorded, expected);
            let base = Store::open_reader(&dir.index()).unwrap();
            assert_eq!(LayerFileReads::layer_identity(&LayeredStore::open(&path, Box::new(base)).unwrap()).unwrap().recorded, expected);
        } else {
            assert_eq!(Store::open_reader(&path).unwrap().recorded_identity().unwrap(), expected);
            assert_eq!(Store::open_writer(&path).unwrap().recorded_identity().unwrap(), expected);
        }
    }
}

#[test]
fn graph_path_and_record_mismatches_are_refused() {
    for case in ["wrong-name", "changed-field", "copied", "unrecorded"] {
        let dir = TempDir::new(case);
        let f = fields();
        let id = graph_identity(&f);
        let other = "a".repeat(64);
        let path = graph_file_path(&dir.join("state"), &id);
        let wrong = graph_file_path(&dir.join("state"), &other);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        if case == "wrong-name" {
            let store = Store::open_writer(&wrong).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(f.clone()), 1).unwrap();
            drop(store);
            assert!(matches!(Store::open_reader(&wrong), Err(StoreError::IncompatibleStore { path, expected, found: Some(found) }) if path == wrong && expected == other && found == id));
            continue;
        }
        let store = Store::open_writer(&path).unwrap();
        if case != "unrecorded" { store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(f.clone()), 1).unwrap(); }
        drop(store);
        if case == "changed-field" {
            rusqlite::Connection::open(&path).unwrap().execute("UPDATE graph_identity SET repository = 'changed'", []).unwrap();
        }
        let checked = if case == "copied" { std::fs::copy(&path, &wrong).unwrap(); &wrong } else { &path };
        if case == "unrecorded" {
            assert!(matches!(Store::open_reader(checked), Err(StoreError::IncompatibleStore { path: p, expected, found: None }) if p == *checked && expected == id));
        }
        assert!(matches!(Store::open_reader(checked), Err(StoreError::IncompatibleStore { path: p, .. }) if p == *checked), "{case}");
        assert!(matches!(Store::open_writer(checked), Err(StoreError::IncompatibleStore { path: p, .. }) if p == *checked), "{case}");
    }
}

#[test]
fn own_generation_records_location_and_refuses_copies() {
    for (case, inputs) in [
        ("generation", [
            OwnGenerationInputs { scope_digest: "scope-a".into(), outside_inputs_digest: "outside-a".into(), sparse_membership: Some(vec!["src".into(), "docs/read me".into()]) },
            OwnGenerationInputs { scope_digest: "scope-b".into(), outside_inputs_digest: "outside-b".into(), sparse_membership: None },
        ]),
        ("folder", [
            OwnGenerationInputs { scope_digest: "scope-c".into(), outside_inputs_digest: "outside-c".into(), sparse_membership: None },
            OwnGenerationInputs { scope_digest: "scope-d".into(), outside_inputs_digest: "outside-d".into(), sparse_membership: Some(vec!["nested/path".into(), "with\"quote".into()]) },
        ]),
    ] {
        let dir = TempDir::new("own-generation");
        let folder = dir.join("repo");
        let index = folder.join(".ccting");
        std::fs::create_dir_all(&index).unwrap();
        let path = own_generation_file_path(&index, 3);
        assert_eq!(path.file_name().unwrap(), "ccting-own-3.db");
        let own = OwnGeneration { folder: folder.canonicalize().unwrap().to_str().unwrap().into(), index_folder: ".ccting".into(), generation: 3 };
        let pins = vec![
            LayerBelow { depth: 2, identity: "far".into(), commit: "far-commit".into(), scope_digest: "far-scope".into() },
            LayerBelow { depth: 1, identity: "near".into(), commit: "near-commit".into(), scope_digest: "near-scope".into() },
        ];
        for (row, input) in inputs.into_iter().enumerate() {
            let store = if case == "generation" {
                let base = Store::open_writer(&dir.index()).unwrap();
                if row == 0 { LayeredStore::create(&path, Box::new(base)).unwrap().into_store() }
                else { LayeredStore::open(&path, Box::new(base)).unwrap().into_store() }
            } else { Store::open_writer(&path).unwrap() };
            let layers_below = if row == 0 { pins.clone() } else { vec![] };
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Own { generation: own.clone(), inputs: input.clone(), layers_below: layers_below.clone() }, 1).unwrap();
            let expected = Some(RecordedIdentity::Own { generation: own.clone(), inputs: input });
            assert_eq!(store.recorded_identity().unwrap(), expected, "{case} row {row} writer");
            drop(store);
            if case == "generation" {
                let base = Store::open_reader(&dir.index()).unwrap();
                let reader = LayeredStore::open_reader(&path, Box::new(base)).unwrap().into_store();
                assert_eq!(reader.recorded_identity().unwrap(), expected, "{case} row {row} reader");
                let expected_pins = if row == 0 { vec![pins[1].clone(), pins[0].clone()] } else { vec![] };
                assert_eq!(reader.layers_below_nearest_first().unwrap(), expected_pins, "{case} row {row} pins");
                drop(reader);
                let base = Store::open_reader(&dir.index()).unwrap();
                assert_eq!(LayeredStore::open(&path, Box::new(base)).unwrap().into_store().recorded_identity().unwrap(), expected, "{case} row {row} reopened writer");
            } else {
                assert_eq!(Store::open_reader(&path).unwrap().recorded_identity().unwrap(), expected, "{case} row {row} reader");
                assert_eq!(Store::open_writer(&path).unwrap().recorded_identity().unwrap(), expected, "{case} row {row} reopened writer");
            }
            let count: i64 = rusqlite::Connection::open(&path).unwrap().query_row("SELECT COUNT(*) FROM own_generation", [], |row| row.get(0)).unwrap();
            assert_eq!(count, 1, "{case} row {row}");
        }
        let copy = if case == "generation" { own_generation_file_path(&index, 4) } else {
            let other = dir.join("other").join(".ccting");
            std::fs::create_dir_all(&other).unwrap();
            own_generation_file_path(&other, 3)
        };
        std::fs::copy(&path, &copy).unwrap();
        let (reader, writer) = if case == "generation" {
            (LayeredStore::open_reader(&copy, Box::new(Store::open_reader(&dir.index()).unwrap())).map(drop),
             LayeredStore::open(&copy, Box::new(Store::open_reader(&dir.index()).unwrap())).map(drop))
        } else {
            (Store::open_reader(&copy).map(drop), Store::open_writer(&copy).map(drop))
        };
        assert!(matches!(reader, Err(StoreError::IncompatibleStore { path, .. }) if path == copy), "{case}");
        assert!(matches!(writer, Err(StoreError::IncompatibleStore { path, .. }) if path == copy), "{case}");
    }
}

#[test]
fn graph_record_refuses_other_store_formats_without_writing() {
    for (store_format, overlay) in [(15, false), (15, true), (17, false), (17, true)] {
        let dir = TempDir::new("graph-format");
        let fields = GraphIdentityFields { store_format, ..fields() };
        let path = graph_file_path(&dir.join("state"), &graph_identity(&fields));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let store = if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            LayeredStore::create(&path, Box::new(base)).unwrap().into_store()
        } else { Store::open_writer(&path).unwrap() };
        let nodes = [crate::rows::node("not-written", "not-written", "a.rs", 1)];
        let batch = StoreBatch { nodes: &nodes, ..Default::default() };
        assert!(
            matches!(store.finish_index_job_recording(&batch, &[("not-written", "value")], &[], &IdentityRecord::Graph(fields), 1),
                Err(StoreError::SchemaVersion { found, expected: 16 }) if found == store_format),
            "format {store_format}"
        );
        assert!(matches!(store.recorded_identity(), Ok(None)), "format {store_format}, overlay {overlay}");
        assert!(store.node_by_id("not-written").unwrap().is_none(), "format {store_format}, overlay {overlay}");
        assert_eq!(store.metadata("not-written").unwrap(), None);
        assert_eq!(store.write_count().unwrap(), 0);
    }
}

#[test]
fn finish_index_job_recording_refuses_incompatible_records_atomically() {
    use crate::rows::node;
    for (case, overlay) in ["different-graph", "graph-over-own", "own-over-graph", "different-own"].into_iter().flat_map(|case| [(case, false), (case, true)]) {
        let dir = TempDir::new(case);
        let path = dir.join("store.db");
        let store = if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            LayeredStore::create(&path, Box::new(base)).unwrap().into_store()
        } else { Store::open_writer(&path).unwrap() };
        let f = fields();
        let own = OwnGeneration { folder: "/a".into(), index_folder: ".ccting".into(), generation: 3 };
        let inputs = OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None };
        let pins = vec![LayerBelow { depth: 1, identity: "kept".into(), commit: "commit".into(), scope_digest: "scope".into() }];
        let changed = vec![LayerBelow { depth: 1, identity: "refused".into(), commit: "other".into(), scope_digest: "other".into() }];
        let (first, second, expected, found) = match case {
            "different-graph" => {
                let other = GraphIdentityFields { commit: "other".into(), ..f.clone() };
                (IdentityRecord::Graph(f.clone()), IdentityRecord::Graph(other.clone()), graph_identity(&f), graph_identity(&other))
            }
            "graph-over-own" => (IdentityRecord::Own { generation: own.clone(), inputs: inputs.clone(), layers_below: pins.clone() }, IdentityRecord::Graph(f.clone()), "/a/.ccting#3".into(), graph_identity(&f)),
            "own-over-graph" => (IdentityRecord::Graph(f.clone()), IdentityRecord::Own { generation: own.clone(), inputs: inputs.clone(), layers_below: changed.clone() }, graph_identity(&f), "/a/.ccting#3".into()),
            _ => (IdentityRecord::Own { generation: own.clone(), inputs: inputs.clone(), layers_below: pins.clone() }, IdentityRecord::Own { generation: OwnGeneration { generation: 4, ..own }, inputs, layers_below: changed }, "/a/.ccting#3".into(), "/a/.ccting#4".into()),
        };
        let (_, count) = store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &first, 1).unwrap();
        let nodes = [node("not-written", "not-written", "a.rs", 1)];
        let batch = StoreBatch { nodes: &nodes, ..Default::default() };
        assert!(matches!(store.finish_index_job_recording(&batch, &[("not-written", "value")], &[], &second, 2), Err(StoreError::IncompatibleStore { path: p, expected: e, found: Some(f) }) if p == path && e == expected && f == found), "{case}");
        assert!(store.node_by_id("not-written").unwrap().is_none(), "{case}");
        assert_eq!(store.metadata("not-written").unwrap(), None, "{case}");
        assert_eq!(store.write_count().unwrap(), count, "{case}, overlay {overlay}");
        let expected_pins = if matches!(case, "graph-over-own" | "different-own") { pins } else { vec![] };
        if overlay {
            assert_eq!(store.layers_below_nearest_first().unwrap(), expected_pins, "{case}, overlay {overlay}");
        } else {
            let connection = rusqlite::Connection::open(&path).unwrap();
            let mut query = connection.prepare("SELECT depth, identity, \"commit\", scope_digest FROM layers_below ORDER BY depth").unwrap();
            let rows = query.query_map([], |row| Ok(LayerBelow { depth: row.get(0)?, identity: row.get(1)?, commit: row.get(2)?, scope_digest: row.get(3)? })).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
            assert_eq!(rows, expected_pins, "{case}, overlay {overlay}");
        }
    }
}

#[test]
fn open_graph_reader() {
    for overlay in [false, true] {
        let dir = TempDir::new("prepared-graph-reader");
        let state = dir.join("state");
        let f = fields();
        let id = graph_identity(&f);
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let prepared = preparing_graph_file_path(&state, 1);
        assert_eq!(prepared, state.join("graphs/preparing/1.db"));
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        let path = state.join("graphs").join(format!("{id}.db"));
        assert!(matches!(Store::open_registered_graph_reader(&registry, &id), Err(StoreError::NoIndex { path: p }) if p == path));
        if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            let base: std::sync::Arc<dyn store::OverlayBase> = std::sync::Arc::new(base);
            assert!(matches!(LayeredStore::open_registered_graph_reader(&registry, &id, base), Err(StoreError::NoIndex { path: p }) if p == path));
        }
        if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            let layer = LayeredStore::create(&prepared, Box::new(base)).unwrap();
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(f.clone()), 1).unwrap();
        } else {
            let store = Store::open_writer(&prepared).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(f.clone()), 1).unwrap();
        }
        std::fs::rename(&prepared, &path).unwrap();
        let expected = Some(RecordedIdentity::Graph { identity: id.clone(), fields: f });
        let states = if overlay {
            let base = Store::open_reader(&dir.index()).unwrap();
            let base: std::sync::Arc<dyn store::OverlayBase> = std::sync::Arc::new(base);
            let reader = LayeredStore::open_registered_graph_reader(&registry, &id, base).unwrap();
            assert_eq!(LayerFileReads::layer_identity(&reader).unwrap().recorded, expected);
            reader.read_one_state(|_| Ok(())).unwrap()
        } else {
            let reader = Store::open_registered_graph_reader(&registry, &id).unwrap();
            assert_eq!(reader.recorded_identity().unwrap(), expected);
            reader.read_one_state(|_| Ok(())).unwrap()
        };
        let StateRead::Read { states, .. } = states else { panic!("overlay {overlay}: unsettled") };
        assert_eq!(states[0].origin, None, "overlay {overlay}");
        let generic = if overlay {
            let base = Store::open_reader(&dir.index()).unwrap();
            let base: std::sync::Arc<dyn store::OverlayBase> = std::sync::Arc::new(base);
            LayeredStore::open_reader(&path, base).unwrap().read_one_state(|_| Ok(())).unwrap()
        } else {
            Store::open_reader(&path).unwrap().read_one_state(|_| Ok(())).unwrap()
        };
        let StateRead::Read { states, .. } = generic else { panic!("overlay {overlay}: generic open unsettled") };
        assert_eq!(states[0].origin, None, "overlay {overlay}: generic open");
        let other = "a".repeat(64);
        let wrong = state.join("graphs").join(format!("{other}.db"));
        std::fs::copy(&path, &wrong).unwrap();
        if overlay {
            let base = Store::open_reader(&dir.index()).unwrap();
            let base: std::sync::Arc<dyn store::OverlayBase> = std::sync::Arc::new(base);
            assert!(matches!(LayeredStore::open_registered_graph_reader(&registry, &other, base), Err(StoreError::IncompatibleStore { path, expected, found: Some(found) }) if path == wrong && expected == other && found == id));
        } else {
            assert!(matches!(Store::open_registered_graph_reader(&registry, &other), Err(StoreError::IncompatibleStore { path, expected, found: Some(found) }) if path == wrong && expected == other && found == id));
        }
    }
}
