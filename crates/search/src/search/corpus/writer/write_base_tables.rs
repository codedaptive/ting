use persistence_kit::{
    BackendConfiguration, SqliteShard, Storage, StorageResult,
    TypedValue::{Int, Null, Text},
};

use super::base_doc_rows::base_doc_rows;
use crate::search::corpus::doc_tier::DocTier;
use crate::search::corpus::insert_rows_chunked::insert_rows_chunked;
use crate::search::corpus::search_meta::SearchMeta;
use crate::search::corpus::unsynced_shard::unsynced_shard;

const TABLES_DDL: &str = "CREATE TABLE search_docs (
    node_id TEXT NOT NULL PRIMARY KEY,
    file_path TEXT NOT NULL,
    length INTEGER NOT NULL,
    tier INTEGER NOT NULL
);
CREATE TABLE search_meta (
    id INTEGER NOT NULL PRIMARY KEY,
    documents INTEGER NOT NULL,
    total_tokens INTEGER NOT NULL,
    base_generation INTEGER NOT NULL,
    delta_generation INTEGER NOT NULL,
    store_revision INTEGER,
    stamp_basis INTEGER
);";
const DOC_COLUMNS: &[&str] = &["node_id", "file_path", "length", "tier"];
const META_COLUMNS: &[&str] = &[
    "id",
    "documents",
    "total_tokens",
    "base_generation",
    "delta_generation",
    "store_revision",
    "stamp_basis",
];

pub(super) fn write_base_tables(
    storage: &dyn Storage,
    docs: &[(&str, &str, Vec<String>)],
    generation: i64,
    old: SearchMeta,
    progress: &mut dyn FnMut(),
) -> Result<SearchMeta, String> {
    let BackendConfiguration::Sqlite { path, .. } = &storage.configuration().backend else {
        return Err("search sidecar: rebuild: the sidecar is not a SQLite file".into());
    };
    let path = format!("{path}.tables.shard");
    let prepared = base_doc_rows(docs, progress);
    SqliteShard::remove_file(&path);
    let (rows, total_tokens) = prepared?;
    let meta = SearchMeta {
        documents: docs.len() as i64,
        total_tokens,
        base_generation: generation,
        delta_generation: old.delta_generation + 1,
        store_revision: None,
        content_basis: false,
    };
    let result = (|| -> StorageResult<()> {
        let shard = unsynced_shard(&path, storage.configuration(), TABLES_DDL)?;
        insert_rows_chunked(
            &shard,
            "search_docs",
            DOC_COLUMNS,
            &rows,
            |&(id, file, length)| {
                vec![
                    Text(id.into()),
                    Text(file.into()),
                    Int(length),
                    Int(DocTier::Base as i64),
                ]
            },
            progress,
        )?;
        shard.insert(
            "search_meta",
            META_COLUMNS,
            &[vec![
                Int(1),
                Int(meta.documents),
                Int(meta.total_tokens),
                Int(meta.base_generation),
                Int(meta.delta_generation),
                Null,
                Null,
            ]],
        )?;
        shard.close()?;
        let docs = DOC_COLUMNS.join(", ");
        let fields = META_COLUMNS.join(", ");
        storage.merge_shard(&path, &[
            "DELETE FROM search_docs".into(),
            format!("INSERT INTO search_docs ({docs}) SELECT {docs} FROM shard.search_docs ORDER BY node_id"),
            format!("INSERT OR REPLACE INTO search_meta ({fields}) SELECT {fields} FROM shard.search_meta"),
        ])
    })();
    SqliteShard::remove_file(&path);
    result.map_err(|err| format!("search sidecar: rebuild: {err}"))?;
    Ok(meta)
}
