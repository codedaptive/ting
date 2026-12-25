// codechi:test zit
use super::*;
use ::resolve::store_driver::{
    resolve_store_references_in_files_parallel_over, resolve_store_references_in_files_with_progress,
    PoolStart,
};
use ::store::Store;

fn scoped_seed(label: &str) -> TempStore {
    let mut references: Vec<_> = (1..=1_000)
        .map(|line| reference("caller", "helper", EdgeKind::Calls, line))
        .collect();
    references.extend(
        (1_001..=1_003).map(|line| reference("caller", "ghost", EdgeKind::Calls, line)),
    );
    references.push(reference("caller", "ghost", EdgeKind::Extends, 1_004));
    for (kind, line) in [
        (EdgeKind::Calls, 1),
        (EdgeKind::Calls, 2),
        (EdgeKind::Calls, 3),
        (EdgeKind::Extends, 4),
    ] {
        let mut r = reference("caller", "helper", kind, line);
        r.file_path = Some("b.ts".into());
        references.push(r);
    }
    seed(label, &references)
}

#[test]
fn zit_scoped_parallel_gives_the_same_graph_as_sequential() {
    let parallel = scoped_seed("scoped-parallel");
    let sequential = scoped_seed("scoped-sequential");
    let files = vec!["a.ts".to_string()];
    let other_files = vec!["b.ts".to_string()];
    let untouched = parallel
        .store
        .pending_references_in_files_after(&other_files, 0, 10, None)
        .unwrap();
    assert_eq!(untouched.len(), 4);

    let mut reports = Vec::new();
    let db = parallel.store.path();
    let result = resolve_store_references_in_files_parallel_over(
        &parallel.store,
        move || Store::open_reader(db),
        &parallel.root(),
        &files,
        ParallelResolve {
            workers: 2,
            chunk: 50,
            min_refs: 0,
        },
        1_004,
        &mut |n| {
            reports.push(n);
            if n == 1_004 {
                std::ops::ControlFlow::Break(())
            } else {
                std::ops::ControlFlow::Continue(())
            }
        },
    )
    .unwrap();
    assert_eq!(result.pool, PoolStart::Started { workers: 2 });
    let actual = result.run;
    let ctx = StoreContext::new(&sequential.store, sequential.root());
    let imports = JsImportResolver::new();
    let expected = resolve_store_references_in_files_with_progress(
        &sequential.store,
        &ctx,
        Some(&imports),
        &files,
        1_004,
        &mut |_| std::ops::ControlFlow::Continue(()),
    )
    .unwrap();

    assert!(!actual.stopped);
    assert_eq!(actual, expected);
    assert_eq!(snapshot(&parallel), snapshot(&sequential));
    assert_eq!(
        (actual.stats.total, actual.stats.resolved, actual.stats.unresolved),
        (1_004, 1_000, 4)
    );
    assert_eq!(
        (actual.edges, actual.deleted, actual.parked, actual.counts.pending_references),
        (1_000, 1_000, 4, 4)
    );
    assert_eq!(
        parallel
            .store
            .pending_references_in_files_after(&other_files, 0, 10, None)
            .unwrap(),
        untouched
    );
    assert_eq!(reports.last(), Some(&1_004));
    assert!(reports[0] > 0);
    assert!(reports.windows(2).all(|pair| pair[0] < pair[1]));
}
