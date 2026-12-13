//! `OracleTable`: the fork's `nodes` + `nodes_fts` (schema.sql: external content, default unicode61 tokenizer, the
//! insert trigger) in a temp database file run through the outside `sqlite3` (`fts5_oracle_sqlite3`), the oracle the
//! FTS5 port is checked against.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::fts5_oracle_sqlite3::{hex_bytes, hex_f64, hex_text, run_sqlite3, sql_text, SQLITE3};

/// One node's FTS columns in `nodes_fts` order: id, name, qualified_name, docstring, signature. `None` is SQL NULL.
pub type OracleRow = [Option<String>; 5];

/// The `nodes_fts` column names, in order.
pub const COLUMNS: [&str; 5] = ["id", "name", "qualified_name", "docstring", "signature"];

/// The fork's FTS score.
const BM25: &str = "bm25(nodes_fts, 0, 20, 5, 1, 2)";

const SCHEMA: &str =
    "CREATE TABLE nodes (id TEXT PRIMARY KEY, name TEXT NOT NULL, qualified_name TEXT NOT NULL,
                         docstring TEXT, signature TEXT);
     CREATE VIRTUAL TABLE nodes_fts USING fts5(
         id, name, qualified_name, docstring, signature, content='nodes', content_rowid='rowid');
     CREATE TRIGGER nodes_ai AFTER INSERT ON nodes BEGIN
         INSERT INTO nodes_fts(rowid, id, name, qualified_name, docstring, signature)
         VALUES (NEW.rowid, NEW.id, NEW.name, NEW.qualified_name, NEW.docstring, NEW.signature);
     END;
     CREATE VIRTUAL TABLE nodes_vocab USING fts5vocab('nodes_fts', 'instance');\n";

static NEXT_DB: AtomicUsize = AtomicUsize::new(0);

/// A temp database file holding the fork's FTS table over the given rows (rowid = 1 + index); removed on drop.
pub struct OracleTable {
    db: String,
}

impl OracleTable {
    /// Create the tables as the fork's schema does and insert `rows` through the trigger, in one transaction.
    pub fn new(rows: &[OracleRow]) -> OracleTable {
        let n = NEXT_DB.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("tessera-fts5-oracle-{}-{n}.db", std::process::id()));
        let table = OracleTable {
            db: path.to_str().expect("a UTF-8 temp path").to_string(),
        };
        let mut script = format!("{SCHEMA}BEGIN;\n");
        for (i, row) in rows.iter().enumerate() {
            let values: Vec<String> = row.iter().map(|v| sql_text(v.as_deref())).collect();
            script += &format!(
                "INSERT INTO nodes (rowid, id, name, qualified_name, docstring, signature) VALUES ({}, {});\n",
                i + 1,
                values.join(", ")
            );
        }
        script += "COMMIT;\n";
        run_sqlite3(&table.db, &script).unwrap_or_else(|e| {
            panic!("{SQLITE3} could not build the FTS5 oracle's table (it needs an FTS5-capable sqlite3): {e}")
        });
        table
    }

    /// `sqlite_version()` of the oracle's sqlite3.
    pub fn sqlite_version(&self) -> String {
        run_sqlite3(&self.db, "SELECT sqlite_version();")
            .expect("sqlite_version")
            .remove(0)
    }

    /// Every token FTS5 indexed, from `fts5vocab` (instance): per rowid, per column, the token bytes in position
    /// order. Asserts the positions run 0, 1, 2, ... with no gaps.
    pub fn tokens(&self) -> HashMap<i64, Vec<Vec<Vec<u8>>>> {
        let mut by_row: HashMap<i64, Vec<Vec<(i64, Vec<u8>)>>> = HashMap::new();
        for line in run_sqlite3(
            &self.db,
            "SELECT hex(term), doc, col, offset FROM nodes_vocab;",
        )
        .expect("read vocab")
        {
            let f: Vec<&str> = line.split('|').collect();
            let doc: i64 = f[1].parse().expect("doc");
            let c = COLUMNS
                .iter()
                .position(|&n| n == f[2])
                .expect("known column");
            let offset: i64 = f[3].parse().expect("offset");
            by_row.entry(doc).or_insert_with(|| vec![Vec::new(); 5])[c]
                .push((offset, hex_bytes(f[0])));
        }
        by_row
            .into_iter()
            .map(|(doc, cols)| {
                let cols = cols
                    .into_iter()
                    .map(|mut col| {
                        col.sort();
                        for (i, (offset, _)) in col.iter().enumerate() {
                            assert_eq!(
                                *offset,
                                i as i64,
                                "row {doc}: token positions have a gap (sqlite3 {})",
                                self.sqlite_version()
                            );
                        }
                        col.into_iter().map(|(_, term)| term).collect()
                    })
                    .collect();
                (doc, cols)
            })
            .collect()
    }

    /// The rows `MATCH expr` returns with `bm25(nodes_fts, 0, 20, 5, 1, 2)`, as the fork's FTS query reads them (no
    /// filters, no limit), sorted by rowid. An FTS5 error comes back as the error text sqlite3 printed.
    pub fn bm25(&self, expr: &str) -> Result<Vec<(i64, f64)>, String> {
        let sql = format!(
            "SELECT nodes_fts.rowid, hex(ieee754_to_blob({BM25})) FROM nodes_fts WHERE nodes_fts MATCH {};",
            sql_text(Some(expr))
        );
        let mut rows: Vec<(i64, f64)> = run_sqlite3(&self.db, &sql)?
            .iter()
            .map(|line| {
                let (rowid, score) = line.split_once('|').expect("rowid|score");
                (rowid.parse().expect("rowid"), self.score(score))
            })
            .collect();
        rows.sort_by_key(|r| r.0);
        Ok(rows)
    }

    /// The fork's FTS query as `searchNodesFTS` runs it without filters (`... ORDER BY score LIMIT ? OFFSET ?`):
    /// each row's node id and `bm25(nodes_fts, 0, 20, 5, 1, 2)`, in SQLite's order. An FTS5 error comes back as the
    /// error text sqlite3 printed.
    pub fn fork_fts(
        &self,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<(String, f64)>, String> {
        let sql = format!(
            "SELECT hex(nodes.id), hex(ieee754_to_blob({BM25})), {BM25} as score FROM nodes_fts \
             CROSS JOIN nodes ON nodes.rowid = nodes_fts.rowid WHERE nodes_fts MATCH {} \
             ORDER BY score LIMIT {limit} OFFSET {offset};",
            sql_text(Some(expr))
        );
        Ok(run_sqlite3(&self.db, &sql)?
            .iter()
            .map(|line| self.id_and_score(line))
            .collect())
    }

    /// The fork's LIKE query as `searchNodesLike` runs it without filters: each row's node id and grade, in SQLite's
    /// order (`ORDER BY score DESC, length(name) ASC LIMIT ? OFFSET ?`).
    pub fn fork_like(&self, query: &str, limit: usize, offset: usize) -> Vec<(String, f64)> {
        let (exact, starts, contains) = (
            sql_text(Some(query)),
            sql_text(Some(&format!("{query}%"))),
            sql_text(Some(&format!("%{query}%"))),
        );
        let grade = format!(
            "CASE WHEN name = {exact} THEN 1.0 WHEN name LIKE {starts} THEN 0.9 WHEN name LIKE {contains} THEN 0.8 \
             WHEN qualified_name LIKE {contains} THEN 0.7 ELSE 0.5 END"
        );
        let sql = format!(
            "SELECT hex(nodes.id), hex(ieee754_to_blob({grade})), {grade} as score FROM nodes \
             WHERE (name LIKE {contains} OR qualified_name LIKE {contains} OR name LIKE {starts}) \
             ORDER BY score DESC, length(name) ASC LIMIT {limit} OFFSET {offset};"
        );
        run_sqlite3(&self.db, &sql)
            .expect("run the LIKE query")
            .iter()
            .map(|line| self.id_and_score(line))
            .collect()
    }

    /// A `hex(id)|hex(ieee754_to_blob(score))|score` line as the id and the bit-exact score.
    fn id_and_score(&self, line: &str) -> (String, f64) {
        let f: Vec<&str> = line.split('|').collect();
        (hex_text(f[0]), self.score(f[1]))
    }

    /// A `hex(ieee754_to_blob(score))` field as the bit-exact score; asserts it is an 8-byte float.
    fn score(&self, field: &str) -> f64 {
        hex_f64(field).unwrap_or_else(|| {
            panic!("an 8-byte float: {field:?} (sqlite3 {})", self.sqlite_version())
        })
    }
}

impl Drop for OracleTable {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.db);
    }
}
