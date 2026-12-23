// codechi:test zit
mod integration {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
    use crate::database::query::text_in_chunks::IN_CHUNK;
    use crate::database::test_store::{reference, writer};
    use crate::database::writes::requeue_matched_rows::requeue_matched_rows;
    use crate::{IndexCompletion, StoreBatch};

    struct StopAfterUpdate<'a> {
        inner: &'a dyn RowStore,
        stop: &'a AtomicBool,
        calls: AtomicUsize,
    }

    impl RowStore for StopAfterUpdate<'_> {
        fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
        fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert(t, v, c) }
        fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
            let result = self.inner.update(t, v, p);
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.stop.store(true, Ordering::SeqCst);
            result
        }
        fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(t, p) }
        fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert_sync(t, v) }
        fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert_sync(t, v, c) }
        fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete_sync(t, p) }
        fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, s: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.inner.query(t, p, o, l, s) }
        fn query_projected(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, s: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.inner.query_projected(t, c, p, o, l, s) }
        fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
        fn query_skip_corrupt(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, s: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.inner.query_skip_corrupt(t, p, o, l, s) }
        fn query_projected_skip_corrupt(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, s: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.inner.query_projected_skip_corrupt(t, c, p, o, l, s) }
    }

    #[test]
    fn zit_requeue_matched_rows_keeps_first_chunk_when_stopped() {
        let (_dir, store) = writer("requeue-matched-stop");
        store.begin_index_job(1).unwrap();
        let refs = [reference("a", "one", "first.ts"), reference("b", "two", "first.ts")];
        store.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending).unwrap(), 2);
        let mut matches: Vec<_> = pending.iter().map(|r| (r.row_id.unwrap(), "first.ts".to_string())).collect();
        matches.resize(IN_CHUNK, (-1, "first.ts".into()));
        matches.push((-2, "second.ts".into()));
        let stop = AtomicBool::new(false);
        let result = store.write_transaction(|rows| {
            let wrapped = StopAfterUpdate { inner: rows, stop: &stop, calls: AtomicUsize::new(0) };
            let result = requeue_matched_rows(&wrapped, matches, Some(&stop))?;
            assert_eq!(wrapped.calls.load(Ordering::SeqCst), 1);
            Ok(result)
        }).unwrap();
        assert!(result.stopped);
        assert_eq!(result.value, (2, BTreeSet::from(["first.ts".to_string()])));
        let names: Vec<_> = store.pending_references_after(0, 10, None).unwrap().into_iter().map(|r| r.reference_name).collect();
        assert_eq!(names, ["one", "two"]);
        assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    }
}
