// codechi:test zit
use std::path::Path;

use store::identity::{GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::registry::{BranchNewest, JobTarget, LeaseHolder, LeaseRecord, LeasedStore, OwnLayerKey, PreparingGraph, ProcessProbe, Registry, RegistryStore, RetireOutcome, StoreState, View, ViewGraph, ViewOutcome};
use store::{LayeredStore, Store, StoreBatch};

use crate::temp_dir::TempDir;

const IDENTITY: &str = "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c";

fn key(dir: &TempDir) -> OwnLayerKey {
    OwnLayerKey { folder: dir.join("folder").to_str().unwrap().into(), index_folder: ".ccting".into() }
}

fn holder(pid: u32, started_at: i64) -> LeaseHolder {
    LeaseHolder { pid, started_at }
}

fn graph(registry: &Registry, identity: &str, parent: Option<&str>) -> i64 {
    let (id, _) = registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: parent.map(String::from), scope_digest: "scope".into() }).unwrap();
    registry.set_graph_state(id, StoreState::Published, Some(identity)).unwrap();
    id
}

fn generation(registry: &Registry, key: &OwnLayerKey, pins: &[&str]) -> u64 {
    let n = registry.prepare_own_generation(key, &pins.iter().map(|s| (*s).into()).collect::<Vec<_>>()).unwrap();
    registry.set_generation_state(key, n, StoreState::Published).unwrap();
    registry.set_current_generation(key, Some(n)).unwrap();
    n
}

fn taken(registry: &Registry, key: &OwnLayerKey, holder: &LeaseHolder) -> View {
    match registry.take_view(key, holder).unwrap() {
        ViewOutcome::Taken(view) => view,
        other => panic!("expected a view, got {other:?}"),
    }
}

fn lease(view_id: i64, holder: &LeaseHolder, store: LeasedStore) -> LeaseRecord {
    LeaseRecord { view_id, holder: holder.clone(), store }
}

fn graph_file(state: &Path) -> std::path::PathBuf {
    let file = state.join("graphs").join(format!("{IDENTITY}.db"));
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let store = Store::open_writer(&file).unwrap();
    let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
    file
}

fn generation_file(dir: &TempDir, key: &OwnLayerKey, n: u64, finished: bool) {
    let index = Path::new(&key.folder).join(&key.index_folder);
    std::fs::create_dir_all(&index).unwrap();
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&index.join(format!("ccting-own-{n}.db")), Box::new(base)).unwrap();
    let record = IdentityRecord::Own { generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation: n }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below: vec![] };
    layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
    if !finished { layer.begin_index_job(2).unwrap(); }
}

#[test]
fn take_view() {
    for case in ["published", "missing layer", "no current", "retiring pin", "missing pin"] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let key = key(&dir);
        let holder = holder(12, 34);
        if case != "missing layer" {
            graph(&registry, "near", None);
            if case != "missing pin" { graph(&registry, "far", None); }
            if case == "retiring pin" { registry.set_graph_state(1, StoreState::Retiring, None).unwrap(); }
            if case == "no current" { registry.prepare_own_generation(&key, &[]).unwrap(); }
            else { generation(&registry, &key, &["near", "far"]); }
        }
        let outcome = registry.take_view(&key, &holder).unwrap();
        match case {
            "published" => {
                let view = match outcome { ViewOutcome::Taken(view) => view, other => panic!("{case}: {other:?}") };
                assert_eq!(view.key, key, "{case}: key");
                assert_eq!(view.generation, 1, "{case}: generation");
                assert_eq!(view.file, dir.join("folder/.ccting/ccting-own-1.db"), "{case}: file");
                assert_eq!(view.search_index_file, dir.join("folder/.ccting/ccting-own-1.search.db"), "{case}: search");
                assert_eq!(view.graphs, vec![
                    ViewGraph { identity: "near".into(), file: state.join("graphs/near.db"), search_index_file: state.join("graphs/near.search.db") },
                    ViewGraph { identity: "far".into(), file: state.join("graphs/far.db"), search_index_file: state.join("graphs/far.search.db") },
                ], "{case}: pins");
                assert_eq!(registry.read().unwrap().leases, vec![
                    lease(view.view_id, &holder, LeasedStore::Generation { key: key.clone(), generation: 1 }),
                    lease(view.view_id, &holder, LeasedStore::Graph("near".into())),
                    lease(view.view_id, &holder, LeasedStore::Graph("far".into())),
                ], "{case}: leases");
            }
            "retiring pin" | "missing pin" => {
                let identity = if case == "retiring pin" { "near" } else { "far" };
                assert_eq!(outcome, ViewOutcome::PinUnavailable { identity: identity.into() }, "{case}");
                assert!(registry.read().unwrap().leases.is_empty(), "{case}: no leases");
            }
            _ => {
                assert_eq!(outcome, ViewOutcome::NoCurrentGeneration, "{case}");
                assert!(registry.read().unwrap().leases.is_empty(), "{case}: no leases");
            }
        }
    }
}

#[test]
fn retire_store() {
    for case in ["leased", "pinned", "parent", "branch", "job", "held", "current", "grace", "own-job"] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 1000).unwrap();
        let key = key(&dir);
        let id = graph(&registry, "subject", None);
        let store = if case == "current" || case == "own-job" {
            generation(&registry, &key, &[]);
            if case == "own-job" {
                generation(&registry, &key, &[]);
                generation_file(&dir, &key, 1, true);
            }
            RegistryStore::Generation { key: key.clone(), generation: 1 }
        } else { RegistryStore::Graph(id) };
        let file = state.join("graphs/subject.db");
        let search = state.join("graphs/subject.search.db");
        let mut view = None;
        let mut held_job = None;
        let mut own_job = None;
        let expected = match case {
            "leased" => {
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(&file, b"graph").unwrap();
                std::fs::write(&search, b"search").unwrap();
                generation(&registry, &key, &["subject"]);
                view = Some(taken(&registry, &key, &holder(1, 2)));
                registry.set_current_generation(&key, None).unwrap();
                RetireOutcome::Leased
            }
            "pinned" => { generation(&registry, &key, &["subject"]); RetireOutcome::PinnedBy(key.clone()) }
            "parent" => { let child = graph(&registry, "child", Some("subject")); RetireOutcome::ParentOf(child) }
            "branch" => {
                registry.set_branch_newest(&BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "subject".into() }).unwrap();
                RetireOutcome::BranchNewest { repository: "repo".into(), branch: "main".into() }
            }
            "job" => {
                registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }, &["subject".into()]).unwrap();
                RetireOutcome::NeededByJob
            }
            "held" => {
                let job_id = registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }, &[]).unwrap();
                registry.hold_graph(job_id, id).unwrap();
                held_job = Some(job_id);
                RetireOutcome::NeededByJob
            }
            "current" => RetireOutcome::Current,
            "own-job" => {
                own_job = Some(registry.queue_job(&JobTarget::Folder { key: key.clone(), chain: vec![] }, &[]).unwrap());
                RetireOutcome::NeededByJob
            }
            _ => RetireOutcome::RebuildGrace { until: 2000 },
        };
        let now = if case == "grace" { 1500 } else { 2000 };
        assert_eq!(registry.retire_store(&store, now, 1000).unwrap(), expected, "{case}: keeper");
        if case == "leased" {
            assert!(file.is_file() && search.is_file(), "{case}: files kept");
            assert_eq!(registry.read().unwrap().graphs.len(), 1, "{case}: row kept");
            assert_eq!(registry.end_view(&holder(1, 2), view.unwrap().view_id).unwrap(), 2, "{case}: end view");
            assert_eq!(registry.retire_store(&store, 2000, 1000).unwrap(), RetireOutcome::Retired, "{case}: after end");
            assert!(registry.read().unwrap().graphs.is_empty(), "{case}: row removed");
            assert!(!file.exists() && !search.exists(), "{case}: files removed");
        }
        if let Some(job_id) = held_job {
            registry.end_job(job_id).unwrap();
            assert_eq!(registry.retire_store(&store, 2000, 1000).unwrap(), RetireOutcome::Retired, "{case}: after end");
            assert!(registry.read().unwrap().graphs.is_empty(), "{case}: row removed");
        }
        if let Some(job_id) = own_job {
            assert_eq!(registry.read().unwrap().own_layers[0].generations.iter().map(|g| g.generation).collect::<Vec<_>>(), vec![1, 2], "{case}: rows kept");
            assert!(dir.join("folder/.ccting/ccting-own-1.db").is_file(), "{case}: file kept");
            registry.end_job(job_id).unwrap();
            assert_eq!(registry.retire_store(&store, 2000, 1000).unwrap(), RetireOutcome::Retired, "{case}: after end");
        }
        if case == "grace" {
            assert_eq!(registry.retire_store(&store, 2000, 1000).unwrap(), RetireOutcome::Retired, "{case}: boundary");
            assert!(registry.read().unwrap().graphs.is_empty(), "{case}: row removed");
        }
    }
}

#[test]
fn discard_store() {
    let dir = TempDir::new("leased-generation");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    let key = key(&dir);
    let holder = holder(10, 20);
    generation(&registry, &key, &[]);
    let view = taken(&registry, &key, &holder);
    generation(&registry, &key, &[]);
    let store = RegistryStore::Generation { key: key.clone(), generation: 1 };
    assert_eq!(registry.discard_store(&store).unwrap(), RetireOutcome::Leased, "non-current lease");
    assert_eq!(registry.read().unwrap().own_layers[0].generations.len(), 2, "generation retained");
    assert_eq!(registry.release_process(&holder).unwrap(), 1, "released");
    assert_eq!(registry.discard_store(&store).unwrap(), RetireOutcome::Retired, "after release");
    assert_eq!(registry.read().unwrap().own_layers[0].generations.iter().map(|g| g.generation).collect::<Vec<_>>(), vec![2], "generation removed");
    assert_eq!(registry.end_view(&holder, view.view_id).unwrap(), 0, "already released");

    let state = dir.join("state");
    let id = graph(&registry, "subject", None);
    let file = state.join("graphs/subject.db");
    let search = state.join("graphs/subject.search.db");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, b"graph").unwrap();
    std::fs::write(&search, b"search").unwrap();
    let job = registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }, &[]).unwrap();
    registry.hold_graph(job, id).unwrap();
    let before = registry.read().unwrap().graphs;
    let store = RegistryStore::Graph(id);
    assert_eq!(registry.discard_store(&store).unwrap(), RetireOutcome::NeededByJob, "held graph");
    assert_eq!(registry.read().unwrap().graphs, before, "held graph rows unchanged");
    assert_eq!(std::fs::read(&file).unwrap(), b"graph");
    assert_eq!(std::fs::read(&search).unwrap(), b"search");
    registry.end_job(job).unwrap();
    assert_eq!(registry.discard_store(&store).unwrap(), RetireOutcome::Retired, "after end job");
    assert!(registry.read().unwrap().graphs.is_empty());
    assert!(!file.exists() && !search.exists());
}

#[test]
fn re_record_view() {
    let dir = TempDir::new("re-record");
    let state = dir.join("state");
    let file = graph_file(&state);
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.adopt_graph(&file, 101).unwrap();
    let key = key(&dir);
    let holder = holder(11, 22);
    generation(&registry, &key, &[IDENTITY]);
    taken(&registry, &key, &holder);
    let original = taken(&registry, &key, &holder);
    drop(registry);
    std::fs::remove_file(state.join("ccting-graphs.db")).unwrap();
    let rebuilt = Registry::open_rebuilding(&state, 1000).unwrap();
    let restored = match rebuilt.re_record_view(&holder, &original).unwrap() {
        ViewOutcome::Taken(view) => view,
        other => panic!("re-record: {other:?}"),
    };
    assert_ne!(restored.view_id, original.view_id, "re-record: new view id");
    let mut expected = original.clone();
    expected.view_id = restored.view_id;
    assert_eq!(restored, expected, "re-record: view preserved");
    assert_eq!(rebuilt.read().unwrap().leases, vec![
        lease(restored.view_id, &holder, LeasedStore::Generation { key: key.clone(), generation: 1 }),
        lease(restored.view_id, &holder, LeasedStore::Graph(IDENTITY.into())),
    ], "re-record: leases before adoption");
    let id = rebuilt.adopt_graph(&file, 1001).unwrap();
    assert_eq!(rebuilt.retire_store(&RegistryStore::Graph(id), 2000, 1000).unwrap(), RetireOutcome::Leased, "re-record: adopted graph protected");
    assert!(file.is_file(), "re-record: graph file retained");

    for case in ["retiring graph", "retiring generation"] {
        let dir = TempDir::new(case);
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        let key = OwnLayerKey { folder: dir.join("folder").to_str().unwrap().into(), index_folder: ".ccting".into() };
        let process = LeaseHolder { pid: 11, started_at: 22 };
        graph(&registry, "near", None);
        generation(&registry, &key, &["near"]);
        let view = taken(&registry, &key, &process);
        assert_eq!(registry.end_view(&process, view.view_id).unwrap(), 2, "{case}: setup release");
        let expected = if case == "retiring graph" {
            registry.set_graph_state(1, StoreState::Retiring, None).unwrap();
            ViewOutcome::PinUnavailable { identity: "near".into() }
        } else {
            registry.set_generation_state(&key, 1, StoreState::Retiring).unwrap();
            ViewOutcome::NoCurrentGeneration
        };
        assert_eq!(registry.re_record_view(&process, &view).unwrap(), expected, "{case}: refused");
        assert!(registry.read().unwrap().leases.is_empty(), "{case}: no leases written");
    }
}

#[test]
fn end_view() {
    let dir = TempDir::new("end-view-rebuilt");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    let key = key(&dir);
    let a = holder(1, 10);
    let b = holder(1, 11);
    graph(&registry, "near", None);
    generation(&registry, &key, &["near"]);
    let original = taken(&registry, &key, &a);
    drop(registry);
    std::fs::remove_file(state.join("ccting-graphs.db")).unwrap();
    let rebuilt = Registry::open_rebuilding(&state, 1000).unwrap();
    let restored = match rebuilt.re_record_view(&b, &original).unwrap() {
        ViewOutcome::Taken(view) => view,
        other => panic!("recycled view: {other:?}"),
    };
    assert_eq!(restored.view_id, original.view_id, "recycled view: id collision");
    assert_eq!(rebuilt.end_view(&a, original.view_id).unwrap(), 0, "recycled view: wrong holder");
    assert_eq!(rebuilt.read().unwrap().leases, vec![
        lease(restored.view_id, &b, LeasedStore::Generation { key, generation: 1 }),
        lease(restored.view_id, &b, LeasedStore::Graph("near".into())),
    ], "recycled view: other holder retained");
    assert_eq!(rebuilt.end_view(&b, restored.view_id).unwrap(), 2, "recycled view: owner released");
    assert!(rebuilt.read().unwrap().leases.is_empty(), "recycled view: no leases remain");
}

struct Gone(Vec<LeaseHolder>);

impl ProcessProbe for Gone {
    fn is_alive(&self, holder: &LeaseHolder) -> bool { !self.0.contains(holder) }
}

#[test]
fn release_gone() {
    let dir = TempDir::new("release-gone");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    let key = key(&dir);
    let a = holder(5, 10);
    let b = holder(5, 11);
    graph(&registry, "near", None);
    generation(&registry, &key, &["near"]);
    taken(&registry, &key, &a);
    taken(&registry, &key, &a);
    let kept = taken(&registry, &key, &b);
    assert_eq!(registry.release_gone(&Gone(vec![a.clone()])).unwrap(), vec![a], "gone: one distinct holder");
    assert_eq!(registry.read().unwrap().leases, vec![
        lease(kept.view_id, &b, LeasedStore::Generation { key, generation: 1 }),
        lease(kept.view_id, &b, LeasedStore::Graph("near".into())),
    ], "gone: other process instance kept");
    assert!(registry.release_gone(&Gone(vec![])).unwrap().is_empty(), "gone: none");
}

#[test]
fn adopt_own_layer() {
    let dir = TempDir::new("leased-unfinished");
    let state = dir.join("state");
    let key = key(&dir);
    generation_file(&dir, &key, 1, true);
    generation_file(&dir, &key, 2, false);
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    let view = View { view_id: 42, key: key.clone(), generation: 2, file: dir.join("folder/.ccting/ccting-own-2.db"), search_index_file: dir.join("folder/.ccting/ccting-own-2.search.db"), graphs: vec![] };
    assert!(matches!(registry.re_record_view(&holder(1, 2), &view).unwrap(), ViewOutcome::Taken(_)), "adopt: lease recorded");
    assert_eq!(registry.adopt_own_layer(&key, 200).unwrap(), Some(1), "adopt: finished generation selected");
    assert!(view.file.is_file(), "adopt: leased unfinished generation retained");
    assert_eq!(registry.read().unwrap().own_layers[0].current_generation, Some(1), "adopt: current generation");
}

#[test]
fn remove_unnamed_file() {
    for (case, search) in [("graph", false), ("search", true)] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let file = state.join("graphs").join(format!("{IDENTITY}.db"));
        let search_file = state.join("graphs").join(format!("{IDENTITY}.search.db"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        if !search { std::fs::write(&file, b"graph").unwrap(); }
        std::fs::write(&search_file, b"search").unwrap();
        let view = View { view_id: 42, key: key(&dir), generation: 1, file: dir.join("folder/.ccting/ccting-own-1.db"), search_index_file: dir.join("folder/.ccting/ccting-own-1.search.db"), graphs: vec![ViewGraph { identity: IDENTITY.into(), file: file.clone(), search_index_file: search_file.clone() }] };
        assert!(matches!(registry.re_record_view(&holder(1, 2), &view).unwrap(), ViewOutcome::Taken(_)), "{case}: lease recorded");
        assert!(!registry.remove_unnamed_file(if search { &search_file } else { &file }).unwrap(), "{case}: lease blocks removal");
        assert_eq!(file.is_file(), !search, "{case}: graph file");
        assert!(search_file.is_file(), "{case}: search file retained");
    }
}
