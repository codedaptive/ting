// codechi:test zit
mod integration {
    use std::cell::Cell;
    use shared::EdgeKind;
    use crate::database::test_store::{edge, file, node, reference, writer};
    use crate::{LayeredStore, ResolveBatchReport, StoreBatch};

    #[test]
    fn zit_persist_resolve_batch_with_stop() {
        for (layered, stop_at) in [(false, 0), (false, usize::MAX), (false, 1), (true, 0), (true, usize::MAX), (true, 1)] {
            let stopped = stop_at != usize::MAX;
            let (dir, base) = writer("persist-resolve-batch-stop");
            let refs = [reference("a", "resolve", "a.ts"), reference("a", "fail", "a.ts")];
            base.write_batch(&StoreBatch {
                nodes: &[node("a", "a", "a.ts", 1), node("b", "b", "b.ts", 1)],
                files: &[file("a.ts", "a"), file("b.ts", "b")],
                references: &refs, ..Default::default()
            }).unwrap();
            let store = if layered { LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap().into_store() } else { base };
            let pending = store.pending_references_after(0, 10, None).unwrap();
            assert_eq!(pending.len(), 2);
            let before = store.revision().unwrap();
            let new_edge = edge("a", "b", EdgeKind::Calls, Some(1));
            let calls = Cell::new(0);
            let stop = || {
                let count = calls.get();
                calls.set(count + 1);
                count >= stop_at
            };
            let result = store.persist_resolve_batch_with_stop(
                &[new_edge.clone()], &[pending[0].row_id.unwrap()], &pending[1..2], &stop,
            ).unwrap();
            assert_eq!(result.stopped, stopped, "layered={layered}");
            if stopped {
                assert_eq!(result.value, ResolveBatchReport::default());
                assert_eq!(store.revision().unwrap(), before);
                assert!(store.edges_out("a", &[]).unwrap().is_empty());
                assert_eq!(store.pending_references_after(0, 10, None).unwrap().len(), 2);
                assert_eq!(store.requeue_parked_references(None).unwrap(), 0);
            } else {
                assert_eq!((result.value.written.edges, result.value.deleted, result.value.parked), (1, 1, 1));
                assert_eq!(store.edges_out("a", &[]).unwrap(), [new_edge]);
                assert!(store.pending_references_after(0, 10, None).unwrap().is_empty());
                assert_eq!(store.requeue_parked_references(None).unwrap(), 1);
            }
        }
    }
}
