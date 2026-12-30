//! Test-only: a writer store in a fresh folder, and small rows to put in it.

use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::FileRecord;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use crate::database::Store;
use crate::database::StoreBatch;
use crate::schema::store_schema;
use crate::schema::LAYER_KIND_KEY;
use crate::schema::LAYER_KIND_OVERLAY;
use crate::test_dir::TestDir;
use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::RowKey;
use persistence_kit::SqliteStorage;
use persistence_kit::Storage;
use persistence_kit::{OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// A writer store at `<fresh folder>/.ccting/ccting.db`. Keep the folder alive as long as the store.
pub(super) fn writer(label: &str) -> (TestDir, Store) {
    let dir = TestDir::new(label);
    let store = Store::open_writer(&dir.join(".ccting/ccting.db")).expect("open a writer");
    (dir, store)
}

/// A function node `id` named `name` in `file` at `line`.
pub(super) fn node(id: &str, name: &str, file: &str, line: u32) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: line,
        end_line: line + 2,
        start_column: 0,
        end_column: 1,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: Some(false),
        is_async: Some(false),
        is_static: Some(false),
        is_abstract: Some(false),
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 1,
    }
}

/// An edge of `kind` from `source` to `target` at `line` (no column).
pub(super) fn edge(source: &str, target: &str, kind: EdgeKind, line: Option<u32>) -> Edge {
    Edge {
        source: source.into(),
        target: target.into(),
        kind,
        metadata: None,
        line,
        column: None,
        provenance: None,
    }
}

/// A pending call reference from `from` to `name`, in `file`.
pub(super) fn reference(from: &str, name: &str, file: &str) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: from.into(),
        reference_name: name.into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 1,
        column: 2,
        file_path: Some(file.into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id: None,
    }
}

/// A file record for `path` with content hash `hash`.
pub(super) fn file(path: &str, hash: &str) -> FileRecord {
    FileRecord {
        path: path.into(),
        content_hash: hash.into(),
        language: Language::Typescript,
        size: 10,
        modified_at: 1,
        indexed_at: 2,
        node_count: 1,
        errors: None,
        test_level: None,
        generated: Some(false),
        reads_env: None,
    }
}

/// Two files: `a.ts` with nodes `a1` (`alpha`) and `a2` (`Beta`), `b.ts` with `b1` (`alpha`); four edges: calls
/// `a1 -> b1` (line 2), `a2 -> b1` (line 6) and `b1 -> a2` (no line), and references `a2 -> a1` (line 7); one pending
/// reference from `a1` (`store.get`).
pub(super) fn seeded(label: &str) -> (TestDir, Store) {
    let (dir, store) = writer(label);
    let nodes = [
        node("a1", "alpha", "a.ts", 1),
        node("a2", "Beta", "a.ts", 5),
        node("b1", "alpha", "b.ts", 1),
    ];
    let edges = [
        edge("a1", "b1", EdgeKind::Calls, Some(2)),
        edge("a2", "b1", EdgeKind::Calls, Some(6)),
        edge("b1", "a2", EdgeKind::Calls, None),
        edge("a2", "a1", EdgeKind::References, Some(7)),
    ];
    let references = [reference("a1", "store.get", "a.ts")];
    let files = [file("a.ts", "ha"), file("b.ts", "hb")];
    let batch = StoreBatch {
        nodes: &nodes,
        edges: &edges,
        references: &references,
        files: &files,
    };
    store.write_batch(&batch).expect("seed");
    (dir, store)
}

pub(super) fn older_overlay(path: &Path) -> SqliteStorage {
    let kit = SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::Sqlite {
        path: path.to_str().unwrap().to_string(),
        busy_timeout_secs: 1.0,
    }))
    .unwrap();
    let mut schema = store_schema();
    schema.version = 4;
    schema.tables.iter_mut().find(|table| table.name == "nodes").unwrap().columns.retain(|column| column.name != "row_id");
    schema.indices.retain(|index| index.name != "idx_nodes_row_id");
    schema.tables.retain(|table| table.name != "name_segment_vocab");
    kit.open(&schema).unwrap();
    rusqlite::Connection::open(path)
        .unwrap()
        .execute("INSERT INTO project_metadata (key,value,updated_at) VALUES (?1,?2,1)", [LAYER_KIND_KEY, LAYER_KIND_OVERLAY])
        .unwrap();
    kit
}

type Fire = Box<dyn Fn(&str, Option<&[&str]>) -> bool + Send + Sync>;

pub(super) fn commit_after_read(
    store: &Store,
    fire: impl Fn(&str, Option<&[&str]>) -> bool + Send + Sync + 'static,
    times: usize,
    action: impl FnMut() + Send + 'static,
) {
    let mut connection = store.lock_connection();
    connection.rows = Arc::new(CommitAfterRead {
        inner: connection.rows.clone(),
        fire: Box::new(fire),
        action: Mutex::new((times, Box::new(action))),
    });
}

struct CommitAfterRead {
    inner: Arc<dyn RowStore>,
    fire: Fire,
    action: Mutex<(usize, Box<dyn FnMut() + Send>)>,
}

impl CommitAfterRead {
    fn after(&self, table: &str, columns: Option<&[&str]>) {
        if (self.fire)(table, columns) {
            let mut action = self.action.lock().unwrap();
            if action.0 > 0 {
                action.0 -= 1;
                (action.1)();
            }
        }
    }
}

impl RowStore for CommitAfterRead {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(t, v)
    }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(t, p)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
        let result = self.inner.count(t, p)?;
        self.after(t, None);
        Ok(result)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let result = self.inner.query(t, p, o, l, f)?;
        self.after(t, Some(&[]));
        Ok(result)
    }
    fn query_projected(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let result = self.inner.query_projected(t, c, p, o, l, f)?;
        self.after(t, Some(c));
        Ok(result)
    }
}
