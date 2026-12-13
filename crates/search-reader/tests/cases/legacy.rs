//! Fixtures from the formats before stamp_basis and unpadded posting lists.
use corpus_kit::engine::{inverted_index_store::IngestPostingsShard, InvertedIndexStore};
use persistence_kit::{
    ColumnDeclaration as Col, SchemaDeclaration, Storage, TableDeclaration, TypedValue,
};
use search_sidecar::{base_path, delta_path, doc_row, sidecar_storage, DocTier, SEARCH_KIT_ID};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;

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

/// The padding term formats 1 and 2 posted every padding document under: a single space.
const LEGACY_PAD_TERM: &str = " ";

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
