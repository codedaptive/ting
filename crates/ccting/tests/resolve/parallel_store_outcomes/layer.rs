// codechi:test zit
use super::*;
use ::resolve::store_driver::{resolve_store_references_parallel_over, PoolStart};
use ::store::{LayeredStore, Store, StoreError};
use std::path::Path;

struct LayerFixture {
    store: Store,
    base: TempStore,
}

fn layer_fixture(label: &str) -> LayerFixture {
    let base = seed(label, &[]);
    let layer = LayeredStore::create(
        &base.root().join("overlay.db"),
        Box::new(Store::open_reader(base.store.path()).unwrap()),
    )
    .unwrap();
    let store = layer.into_store();
    let mut refs: Vec<_> = (1..=1_200)
        .map(|line| reference("caller", "helper", EdgeKind::Calls, line))
        .collect();
    refs.extend((1_201..=1_203).map(|line| reference("caller", "ghost", EdgeKind::Calls, line)));
    store
        .write_batch(&StoreBatch {
            references: &refs,
            ..StoreBatch::default()
        })
        .unwrap();
    assert_eq!(store.counts().unwrap().pending_references, 1_203);
    LayerFixture { store, base }
}

fn layer_table(path: &Path, name: &str) -> Vec<Vec<Value>> {
    let raw = Connection::open(path).unwrap();
    let mut query = raw
        .prepare(&format!("SELECT * FROM {name} ORDER BY id"))
        .unwrap();
    let columns = query.column_count();
    query
        .query_map([], |row| (0..columns).map(|i| row.get(i)).collect())
        .unwrap()
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

fn assert_matches_sequential(actual: &LayerFixture, run: &StoreResolution) {
    let twin = layer_fixture("layer-sequential");
    let ctx = StoreContext::new(&twin.store, twin.base.root());
    let imports = JsImportResolver::new();
    let expected = resolve_store_references_with_progress(
        &twin.store,
        &ctx,
        Some(&imports),
        1_200,
        &mut |_| std::ops::ControlFlow::Continue(()),
    )
    .unwrap();
    assert_eq!(*run, expected);
    assert_eq!((run.edges, run.parked), (1_200, 3));
    for name in ["edges", "unresolved_refs"] {
        assert_eq!(
            layer_table(actual.store.path(), name),
            layer_table(twin.store.path(), name),
            "{name}"
        );
    }
    let edges = actual.store.edges_out("caller", &[EdgeKind::Calls]).unwrap();
    assert!(edges.iter().any(|edge| edge.target == "util"));
}

#[test]
fn zit_layer_pool_opens_the_stack_and_gives_the_sequential_graph() {
    let fixture = layer_fixture("layer-pool");
    let overlay_path = fixture.store.path().to_path_buf();
    let base_path = fixture.base.store.path().to_path_buf();
    let result = resolve_store_references_parallel_over(
        &fixture.store,
        move || {
            LayeredStore::open_reader(&overlay_path, Box::new(Store::open_reader(&base_path)?))
        },
        &fixture.base.root(),
        ParallelResolve {
            workers: 2,
            chunk: 100,
            min_refs: 0,
        },
        1_200,
        &mut |_| std::ops::ControlFlow::Continue(()),
    )
    .unwrap();
    assert_eq!(result.pool, PoolStart::Started { workers: 2 });
    assert_matches_sequential(&fixture, &result.run);
}

#[test]
fn zit_layer_pool_that_cannot_open_shows_failed_and_resolves_sequentially() {
    let fixture = layer_fixture("layer-failed");
    let overlay_path = fixture.store.path().to_path_buf();
    let reason = StoreError::OverlayNeedsBase {
        path: overlay_path.clone(),
    }
    .to_string();
    let result = resolve_store_references_parallel_over(
        &fixture.store,
        move || Store::open_reader(&overlay_path),
        &fixture.base.root(),
        ParallelResolve {
            workers: 2,
            chunk: 100,
            min_refs: 0,
        },
        1_200,
        &mut |_| std::ops::ControlFlow::Continue(()),
    )
    .unwrap();
    assert_eq!(result.pool, PoolStart::Failed { reason });
    assert_matches_sequential(&fixture, &result.run);
}
