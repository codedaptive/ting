use crate::Store;
use persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

type Reads = Arc<Mutex<Vec<(String, Vec<String>)>>>;

pub(in crate::database) fn record_reads(store: &Store) -> Reads {
    let reads = Arc::new(Mutex::new(Vec::new()));
    let mut connection = store.lock_connection();
    connection.rows = Arc::new(RecordingRows {
        inner: connection.rows.clone(),
        reads: reads.clone(),
    });
    reads
}

struct RecordingRows {
    inner: Arc<dyn RowStore>,
    reads: Reads,
}

impl RowStore for RecordingRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(t, v)
    }
    fn upsert(
        &self,
        t: &str,
        v: BTreeMap<String, TypedValue>,
        c: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(t, v, c)
    }
    fn update(
        &self,
        t: &str,
        v: BTreeMap<String, TypedValue>,
        p: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(t, p)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.reads.lock().unwrap().push((t.into(), vec!["count".to_string()]));
        self.inner.count(t, p)
    }
    fn query(
        &self,
        t: &str,
        p: Option<&StoragePredicate>,
        o: &[OrderClause],
        l: Option<usize>,
        f: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.reads.lock().unwrap().push((t.into(), Vec::new()));
        self.inner.query(t, p, o, l, f)
    }
    fn query_projected(
        &self,
        t: &str,
        c: &[&str],
        p: Option<&StoragePredicate>,
        o: &[OrderClause],
        l: Option<usize>,
        f: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.reads
            .lock()
            .unwrap()
            .push((t.into(), c.iter().map(|c| c.to_string()).collect()));
        self.inner.query_projected(t, c, p, o, l, f)
    }
}
