//! Fixtures for the corpus unit tests: nodes with the fields search does not read filled in, sidecars as older
//! formats wrote them, and plain reads of what a writer left on disk.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

use corpus_kit::engine::inverted_index_store::IngestPostingsShard;
use corpus_kit::engine::InvertedIndexStore;
use persistence_kit::{
    ColumnDeclaration as Col, RowStore, SchemaDeclaration, Storage, TableDeclaration, TypedValue,
};

use super::base_path::base_path;
use super::delta_path::delta_path;
use super::doc_row::doc_row;
use super::doc_tier::DocTier;
use super::match_parameters::MATCH_PARAMETERS;
use super::read_search_meta::read_search_meta;
use super::row_int::row_int;
use super::row_text::row_text;
use super::search_kit_id::SEARCH_KIT_ID;
use super::search_meta::SearchMeta;
use super::sidecar_storage::sidecar_storage;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

/// A function node `id` named `name` in `file`, with qualified name `file::name` and no docstring or signature.
pub(super) fn tokens(text: &str) -> Vec<String> {
    text.split(' ').map(str::to_string).collect()
}

pub(super) fn node(id: &str, name: &str, file: &str) -> Node {
    Node {
        id: id.into(),
        kind: NodeKind::Function,
        name: name.into(),
        qualified_name: format!("{file}::{name}"),
        file_path: file.into(),
        language: Language::Typescript,
        start_line: 1,
        end_line: 2,
        start_column: 0,
        end_column: 0,
        docstring: None,
        signature: None,
        visibility: None,
        is_exported: None,
        is_async: None,
        is_static: None,
        is_abstract: None,
        decorators: None,
        type_parameters: None,
        return_type: None,
        updated_at: 0,
    }
}

fn rows_of(sidecar: &Path) -> Arc<dyn RowStore> {
    sidecar_storage(sidecar, 1.0).unwrap().row_store()
}

/// The declaration an older Tessera opened its sidecar with: `search_terms(term)`, `search_docs`, and `search_meta`
/// with `delta_pads`, plus the nullable `store_revision` from format 2 on. Written out here rather than derived from
/// `search_schema`, so it stays what those formats were whatever the current one is.
fn legacy_schema(version: i32) -> SchemaDeclaration {
    let mut meta = vec![
        Col::int("id"),
        Col::int("documents"),
        Col::int("total_tokens"),
        Col::int("base_generation"),
        Col::int("delta_generation"),
        Col::int("delta_pads"),
    ];
    if version >= 2 {
        meta.push(Col::int("store_revision").nullable());
    }
    let docs = vec![
        Col::text("node_id"),
        Col::text("file_path"),
        Col::int("length"),
        Col::int("tier"),
    ];
    let tables = vec![
        TableDeclaration::new("search_terms", vec![Col::text("term")], vec!["term".into()]),
        TableDeclaration::new("search_docs", docs, vec!["node_id".into()]),
        TableDeclaration::new("search_meta", meta, vec!["id".into()]),
    ];
    SchemaDeclaration::new(SEARCH_KIT_ID, version, tables)
}

/// The meta row both old formats get: two documents of six tokens, no base, delta generation 1, one pad.
fn legacy_meta() -> BTreeMap<String, TypedValue> {
    let int = TypedValue::Int;
    BTreeMap::from([
        ("id".to_string(), int(1)),
        ("documents".to_string(), int(2)),
        ("total_tokens".to_string(), int(6)),
        ("base_generation".to_string(), int(0)),
        ("delta_generation".to_string(), int(1)),
        ("delta_pads".to_string(), int(1)),
    ])
}

/// Write a sidecar at `sidecar` as format 1 wrote it (`search_terms`, `search_meta` with `delta_pads` and without
/// `store_revision`, version 1 recorded) with a meta row of two documents, no base and no delta: a corpus a reader
/// opens and answers nothing from.
pub(super) fn format_one_sidecar(sidecar: &Path) {
    let storage = sidecar_storage(sidecar, 1.0).unwrap();
    storage.open(&legacy_schema(1)).unwrap();
    storage
        .row_store()
        .insert("search_meta", legacy_meta())
        .unwrap();
}

/// Write a sidecar at `sidecar` as format 2 wrote it (format 1 plus `search_meta.store_revision`, version 2
/// recorded): `format_one_sidecar`'s meta row stamped with store revision 5, one `search_terms` row per term, and a
/// delta tier posting `n1` under `alpha` and `n2` under `beta`, both live delta rows of `a.ts` in `search_docs`.
pub(super) fn format_two_sidecar(sidecar: &Path) {
    let storage = sidecar_storage(sidecar, 1.0).unwrap();
    storage.open(&legacy_schema(2)).unwrap();
    let rows = storage.row_store();
    let mut meta = legacy_meta();
    meta.insert("store_revision".to_string(), TypedValue::Int(5));
    rows.insert("search_meta", meta).unwrap();
    let delta_storage: Arc<dyn Storage> =
        Arc::new(sidecar_storage(&delta_path(sidecar), 1.0).unwrap());
    let delta = InvertedIndexStore::open_for_storage(&delta_storage).unwrap();
    for (id, term) in [("n1", "alpha"), ("n2", "beta")] {
        let term_row = BTreeMap::from([("term".to_string(), TypedValue::Text(term.into()))]);
        rows.insert("search_terms", term_row).unwrap();
        rows.insert("search_docs", doc_row(id, "a.ts", 3, DocTier::Delta))
            .unwrap();
        delta.index(id, &[term.to_string()]).unwrap();
    }
}

/// The padding term formats 1 and 2 posted every padding document under: a single space.
pub(super) const LEGACY_PAD_TERM: &str = " ";

/// A padding item's id as formats 1 and 2 wrote it.
fn legacy_pad(index: usize) -> String {
    format!("\u{1}pad:{index}")
}

/// Write a sidecar at `sidecar` as format `version` (1 or 2) left a rebuilt and synced corpus, padding included: a
/// base of generation 1 built through `IngestPostingsShard` (as those formats' `build_base` did) holding `n1`
/// (`alpha`, `beta`) and `n2` (`gamma`) plus two padding items under `LEGACY_PAD_TERM`, and a delta holding `n3`
/// (`alphabet`) plus one padding item; `search_docs` rows for the three real nodes only (n1 and n2 base, n3 delta,
/// all of `a.ts`), their terms in `search_terms`, and a meta row counting the real nodes (3 documents, 4 tokens, one
/// delta pad), stamped with store revision 5 in format 2 (format 1 has no such column).
pub(super) fn padded_legacy_sidecar(sidecar: &Path, version: i32) {
    let storage = sidecar_storage(sidecar, 1.0).unwrap();
    storage.open(&legacy_schema(version)).unwrap();
    let rows = storage.row_store();
    let int = TypedValue::Int;
    let mut meta = BTreeMap::from([
        ("id".to_string(), int(1)),
        ("documents".to_string(), int(3)),
        ("total_tokens".to_string(), int(4)),
        ("base_generation".to_string(), int(1)),
        ("delta_generation".to_string(), int(1)),
        ("delta_pads".to_string(), int(1)),
    ]);
    if version >= 2 {
        meta.insert("store_revision".to_string(), int(5));
    }
    rows.insert("search_meta", meta).unwrap();
    for term in ["alpha", "alphabet", "beta", "gamma"] {
        let term_row = BTreeMap::from([("term".to_string(), TypedValue::Text(term.into()))]);
        rows.insert("search_terms", term_row).unwrap();
    }
    for (id, length, tier) in [
        ("n1", 2, DocTier::Base),
        ("n2", 1, DocTier::Base),
        ("n3", 1, DocTier::Delta),
    ] {
        rows.insert("search_docs", doc_row(id, "a.ts", length, tier))
            .unwrap();
    }
    let freqs = |terms: &[&str]| -> HashMap<String, usize> {
        terms.iter().map(|term| (term.to_string(), 1)).collect()
    };
    let base = base_path(sidecar, 1);
    let mut shard =
        IngestPostingsShard::create(base.to_str().unwrap(), storage.configuration()).unwrap();
    shard.add("n1", &freqs(&["alpha", "beta"]), 2);
    shard.add("n2", &freqs(&["gamma"]), 1);
    for index in 0..2 {
        shard.add(&legacy_pad(index), &freqs(&[LEGACY_PAD_TERM]), 1);
    }
    shard.finish().unwrap();
    drop(sidecar_storage(&base, 1.0).unwrap());
    let delta_storage: Arc<dyn Storage> =
        Arc::new(sidecar_storage(&delta_path(sidecar), 1.0).unwrap());
    let delta = InvertedIndexStore::open_for_storage(&delta_storage).unwrap();
    delta.index("n3", &["alphabet".to_string()]).unwrap();
    delta
        .index(&legacy_pad(0), &[LEGACY_PAD_TERM.to_string()])
        .unwrap();
}

/// The sidecar's `search_meta` row.
pub(super) fn meta_of(sidecar: &Path) -> Option<SearchMeta> {
    read_search_meta(rows_of(sidecar).as_ref()).unwrap()
}

/// Every `search_docs` row as `(node id, file, length, tier)`, by node id.
pub(super) fn docs_of(sidecar: &Path) -> Vec<(String, String, i64, i64)> {
    let rows = rows_of(sidecar)
        .query("search_docs", None, &[], None, None)
        .unwrap();
    let mut docs: Vec<_> = rows
        .iter()
        .map(|row| {
            let text = |c| row_text(row, "search_docs", c).unwrap();
            let int = |c| row_int(row, "search_docs", c).unwrap();
            (
                text("node_id"),
                text("file_path"),
                int("length"),
                int("tier"),
            )
        })
        .collect();
    docs.sort();
    docs
}

/// The names of the SQLite objects of `kind` (`table`, `index`) in the file at `path`, sorted: a test-only read of
/// `sqlite_master`, which neither Kit exposes.
pub(super) fn sqlite_objects(path: &Path, kind: &str) -> Vec<String> {
    let connection = rusqlite::Connection::open(path).unwrap();
    let mut statement = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = ?1 ORDER BY name")
        .unwrap();
    let names = statement.query_map([kind], |row| row.get(0)).unwrap();
    names.map(Result::unwrap).collect()
}

/// The column names of `table` in the file at `path`, in declaration order (a test-only `pragma_table_info`).
pub(super) fn sqlite_columns(path: &Path, table: &str) -> Vec<String> {
    let connection = rusqlite::Connection::open(path).unwrap();
    let mut statement = connection
        .prepare("SELECT name FROM pragma_table_info(?1)")
        .unwrap();
    let names = statement.query_map([table], |row| row.get(0)).unwrap();
    names.map(Result::unwrap).collect()
}

fn kit_store(path: &Path) -> InvertedIndexStore {
    let storage: Arc<dyn Storage> = Arc::new(sidecar_storage(path, 1.0).unwrap());
    InvertedIndexStore::open_readonly_for_storage(&storage).unwrap()
}

/// The documents the Kit file at `path` holds (`document_count` through a fresh read-only Kit store).
pub(super) fn kit_document_count(path: &Path) -> usize {
    kit_store(path).document_count().unwrap()
}

/// The item ids the Kit file at `path` posts under `term`, sorted, read through a fresh read-only Kit store with
/// `exhaustive_scan`, which returns every posting, one whose impact rounds to 0 included (`top_k` skips those).
pub(super) fn kit_hits(path: &Path, term: &str) -> Vec<String> {
    let store = kit_store(path);
    let (index, terms) = store.build_index(MATCH_PARAMETERS).unwrap();
    let Some(&term_id) = terms.get(term) else {
        return Vec::new();
    };
    let hits = index.exhaustive_scan(&[(term_id, 1)], store.document_count().unwrap().max(1));
    let mut ids: Vec<String> = hits.into_iter().map(|hit| hit.item_id).collect();
    ids.sort();
    ids
}
