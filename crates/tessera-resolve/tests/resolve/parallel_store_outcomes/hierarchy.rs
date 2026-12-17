use super::*;
use ::resolve_base_model::context::ResolutionContext;

#[test]
fn rit_pooled_inherited_calls_resolve_after_earlier_prerequisite_probes_and_writes() {
    // Three >=1,000-row batches: unresolved probes, the real extends rows, then inherited calls.
    // The assertion observes the final inherited target, not private worker-cache messages.
    let t = inheritance("pooled-probe", 1_000, true);
    let baseline = inheritance("probe-baseline", 1_000, true);
    let expected = sequential(&baseline, 1_000);
    let (actual, reports) = parallel(&t, 2, 1, 0, 1_000);
    assert_eq!(actual, expected);
    assert_eq!(snapshot(&t), snapshot(&baseline));
    assert_eq!(
        (actual.stats.total, actual.deleted, actual.parked),
        (3_000, 2_000, 1_000)
    );
    assert_inherited(&t);
    assert_progress(&reports, 3_000);
}

#[test]
fn rit_pooled_supertype_writes_replace_pending_prerequisites_with_stored_extends_edges() {
    let t = inheritance("pooled-supertype-persist", 1_000, false);
    let tool = symbol(&t, "Tool");
    assert_eq!(
        t.store
            .pending_references_after(0, 2_001, Some(true))
            .unwrap()
            .len(),
        1_000
    );
    let (out, _) = parallel(&t, 2, 7, 0, 1_000);
    assert_eq!(
        (out.stats.total, out.deleted, out.parked),
        (2_000, 2_000, 0)
    );
    assert!(t
        .store
        .references_from(&tool, &[EdgeKind::Extends.into()])
        .unwrap()
        .is_empty());
    assert_inherited(&t);
    assert_eq!(out.counts.pending_references, 0);
    // Public consequence of the original returned-invalidation-ID assertion, not an ID observation.
}

pub(crate) const CASES: &[crate::Case] = &[
    ("rit_public_driver_prerequisite_writes_enable_later_inherited_calls", || {
        let t = inheritance("prerequisite-public", 1, false);
        let caller = symbol(&t, "caller");
        let pending = t.store.pending_references_after(0, 10, None).unwrap();
        let call = pending
            .iter()
            .find(|r| r.reference_kind == EdgeKind::Calls.into())
            .unwrap();
        let ctx = StoreContext::new(&t.store, t.root());
        let before =
            ::resolve_driver::ReferenceResolver::new(&ctx).resolve_all(std::slice::from_ref(call));
        assert!(
            before.resolved.is_empty(),
            "inherited call needs the prerequisite write"
        );
        assert!(t
            .store
            .edges_out(&caller, &[EdgeKind::Calls])
            .unwrap()
            .is_empty());
        let baseline = inheritance("prerequisite-baseline", 1, false);
        let expected = sequential(&baseline, 1);
        let (actual, _) = parallel(&t, 2, 1, 0, 1);
        assert_eq!(actual, expected);
        assert_eq!(snapshot(&t), snapshot(&baseline));
        assert_eq!((actual.stats.total, actual.deleted), (2, 2));
        assert_inherited(&t);
    }),
    ("rit_driver_written_supertype_is_visible_after_reader_context_forget", || {
        let t = inheritance("driver-reader-forget", 1, false);
        let tool = symbol(&t, "Tool");
        let base = symbol(&t, "Base");
        let reader = ::store_handle::Store::open_reader(t.store.path()).unwrap();
        let cached = StoreContext::new(&reader, t.root());
        assert!(cached.get_supertype_nodes(&tool).is_empty());
        let (out, _) = parallel(&t, 2, 1, 0, 1);
        assert_eq!(out.deleted, 2);
        assert_inherited(&t);
        assert!(
            cached.get_supertype_nodes(&tool).is_empty(),
            "reader context kept its earlier answer"
        );
        cached.forget_supertypes([tool.as_str()]);
        let ids = |ctx: &StoreContext<'_>| {
            ctx.get_supertype_nodes(&tool)
                .into_iter()
                .map(|n| n.id)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&cached), [base]);
        assert_eq!(ids(&cached), ids(&StoreContext::new(&reader, t.root())));
    }),
    ("rit_sequential_supertype_rows_are_deleted_before_dependent_calls_finish", || {
        let t = inheritance("sequential-prerequisite-deletion", 1, false);
        let tool = symbol(&t, "Tool");
        let mut states = Vec::new();
        let out = resolve_store_references_parallel(
            &t.store,
            &t.root(),
            ParallelResolve {
                workers: 1,
                chunk: 1,
                min_refs: 0,
            },
            1,
            &mut |total| {
                states.push((
                    total,
                    t.store
                        .references_from(&tool, &[EdgeKind::Extends.into()])
                        .unwrap()
                        .len(),
                ))
            },
        )
        .unwrap();
        assert_eq!(states, [(1, 0), (2, 0)]);
        assert_eq!((out.stats.total, out.deleted), (2, 2));
        assert_inherited(&t);
    }),
];
