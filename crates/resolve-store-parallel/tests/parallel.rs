mod support;

use resolve_base_store::StoreContext;
use support::project;
use resolve_store_driver::{resolve_store_references_with_progress, ParallelResolve};
use resolve_store_parallel::resolve_store_references_parallel;
use shared_model::EdgeKind;

#[test]
fn parallel_batches_persist_the_same_edges_and_failures_as_sequential_resolution() {
    let a = project(501);
    let b = project(501);
    let ctx = StoreContext::new(&a.store, a.root());
    let expected = resolve_store_references_with_progress(&resolve_store_parallel::store_writer(&a.store), &ctx, None, 1002, &mut |_| {}).unwrap();
    let options = ParallelResolve { workers: 2, chunk: 250, min_refs: 0 };
    let mut counts = vec![0];
    let actual = resolve_store_references_parallel(
        &b.store, &b.root(), options, 1002, &mut |n| counts.push(n),
    ).unwrap();
    assert_eq!(actual, expected);
    assert_eq!((actual.edges, actual.parked), (1002, 1002));
    assert!(counts.windows(2).all(|w| w[0] < w[1] && w[1] - w[0] <= 100));
    assert_eq!(counts.last(), Some(&actual.stats.total));
    for id in ["caller-a.ts", "caller-b.ts"] {
        assert_eq!(a.store.edges_out(id, &[]).unwrap(), b.store.edges_out(id, &[]).unwrap());
        let kinds = [EdgeKind::Calls.into()];
        assert_eq!(a.store.references_from(id, &kinds).unwrap(), b.store.references_from(id, &kinds).unwrap());
    }
}
