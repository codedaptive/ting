// codechi:test zit
//! SQLite is a test oracle only: LIKE/length/scan-order parity, all-edge aggregation and legacy schema fallback.

use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;
use rusqlite::{params_from_iter, types::Value, Connection};
use ::shared::Language;
use ::shared::NodeKind;
use ::store::DominantFileResult;
use ::store::NameSubstringOptions;
use ::store::Store;
use ::store::StoreBatch;

#[test]
fn substring_matches_the_same_schema_like_statement_including_scan_plan_ties() {
    let dir = TempDir::new("substring-oracle");
    let store = Store::open_writer(&dir.index()).unwrap();
    let mut nodes = Vec::new();
    // Equal-length insertion, name and kind-index orders deliberately disagree.
    for (i, name) in [
        "zSearch",
        "aSearch",
        "SearchZ",
        "xSéarch",
        "xSÉarch",
        "xS_",
        "éSearch",
        "a\0Search",
        "a\0z",
    ]
    .into_iter()
    .enumerate()
    {
        let mut n = node(
            &format!("n{i}"),
            name,
            &format!("f{}.ts", 9 - i),
            i as u32 + 1,
        );
        n.kind = if i % 2 == 0 {
            NodeKind::Function
        } else {
            NodeKind::Method
        };
        n.language = if i % 3 == 0 {
            Language::Rust
        } else {
            Language::Typescript
        };
        nodes.push(n);
    }
    store
        .write_batch(&StoreBatch {
            nodes: &nodes,
            ..Default::default()
        })
        .unwrap();
    let raw = Connection::open(dir.index()).unwrap();
    for kinds in [
        vec![],
        vec![NodeKind::Function],
        vec![NodeKind::Method, NodeKind::Function],
    ] {
        for languages in [
            vec![],
            vec![Language::Rust],
            vec![Language::Typescript, Language::Rust],
        ] {
            for exclude_prefix in [false, true] {
                for limit in [0, 1, 4, -1, 30] {
                    for text in ["Search", "search", "Séarch", "_", "%", "", "a\0"] {
                        let options = NameSubstringOptions {
                            kinds: kinds.clone(),
                            languages: languages.clone(),
                            exclude_prefix,
                            limit,
                        };
                        let expected = substring_oracle(&raw, text, &options);
                        let hits = store.nodes_by_name_substring(text, &options).unwrap();
                        assert_eq!(
                            hits.iter().map(|h| h.node.id.clone()).collect::<Vec<_>>(),
                            expected,
                            "{text:?} {options:?}"
                        );
                        assert!(hits.iter().all(|h| h.score == 1.0));
                    }
                }
            }
        }
    }
}

fn substring_oracle(raw: &Connection, text: &str, options: &NameSubstringOptions) -> Vec<String> {
    // The full projection matters: selecting id alone permits a covering-index scan with different ties.
    let mut sql = "SELECT nodes.*, 1.0 AS score FROM nodes WHERE name LIKE ?".to_string();
    let mut values = vec![Value::Text(format!("%{text}%"))];
    if options.exclude_prefix {
        sql.push_str(" AND name NOT LIKE ?");
        values.push(Value::Text(format!("{text}%")));
    }
    for (column, terms) in [
        (
            "kind",
            options
                .kinds
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
        ),
        (
            "language",
            options.languages.iter().map(ToString::to_string).collect(),
        ),
    ] {
        if !terms.is_empty() {
            sql.push_str(&format!(
                " AND {column} IN ({})",
                vec!["?"; terms.len()].join(",")
            ));
            values.extend(terms.into_iter().map(Value::Text));
        }
    }
    sql.push_str(" ORDER BY length(name) ASC LIMIT ?");
    values.push(Value::Integer(options.limit));
    raw.prepare(&sql)
        .unwrap()
        .query_map(params_from_iter(values), |row| row.get("id"))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn dominant_matches_the_fork_aggregate_under_misleading_sampled_statistics() {
    let dir = TempDir::new("dominant-plan-oracle");
    let store = Store::open_writer(&dir.index()).unwrap();
    for path in ["src/zeta.ts", "src/alpha.ts"] {
        let ids = [format!("{path}:a"), format!("{path}:b")];
        let nodes = [node(&ids[0], "a", path, 1), node(&ids[1], "b", path, 2)];
        let edges: Vec<_> = (0..25)
            .map(|line| call(&ids[0], &ids[1], Some(line + 1)))
            .collect();
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                ..Default::default()
            })
            .unwrap();
    }
    let raw = Connection::open(dir.index()).unwrap();
    raw.execute_batch("ANALYZE; DELETE FROM sqlite_stat1 WHERE tbl IN ('nodes', 'edges');")
        .unwrap();
    for (table, index, stats) in [
        ("edges", "idx_edges_target_kind", "103526 4 3"),
        ("nodes", "idx_nodes_file", "30684 6 1"),
        ("nodes", "sqlite_autoindex_nodes_1", "30684 1"),
    ] {
        raw.execute(
            "INSERT INTO sqlite_stat1(tbl,idx,stat) VALUES (?1,?2,?3)",
            [table, index, stats],
        )
        .unwrap();
    }
    raw.execute_batch("ANALYZE sqlite_schema").unwrap();
    let sql = "SELECT n.file_path, COUNT(*) AS edge_count FROM edges e CROSS JOIN nodes n ON e.source=n.id CROSS JOIN nodes m ON e.target=m.id WHERE n.file_path=m.file_path GROUP BY n.file_path ORDER BY edge_count DESC,n.file_path";
    let rows: Vec<(String, usize)> = raw
        .prepare(sql)
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let plan: Vec<String> = raw
        .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
        .unwrap()
        .query_map([], |r| r.get(3))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert!(plan[0].starts_with("SCAN e"), "{plan:?}");
    assert!(!plan
        .iter()
        .any(|p| p.contains("SEARCH m USING INDEX idx_nodes_file")));
    assert_eq!(
        store.dominant_file().unwrap(),
        Some(DominantFileResult {
            file_path: rows[0].0.clone(),
            edge_count: rows[0].1,
            next_edge_count: rows[1].1
        })
    );
}

#[test]
fn dominant_without_generated_column_uses_path_filtering_and_still_finds_runner_up() {
    let dir = TempDir::new("dominant-legacy");
    let store = Store::open_writer(&dir.index()).unwrap();
    for (path, count) in [("api/rpc.pb.go", 80), ("plain.ts", 40), ("second.ts", 25)] {
        let ids = [format!("{path}:a"), format!("{path}:b")];
        let nodes = [node(&ids[0], "a", path, 1), node(&ids[1], "b", path, 2)];
        let edges: Vec<_> = (0..count)
            .map(|line| call(&ids[0], &ids[1], Some(line + 1)))
            .collect();
        let mut record = file(path, "h");
        record.generated = Some(true);
        store
            .write_batch(&StoreBatch {
                nodes: &nodes,
                edges: &edges,
                files: &[record],
                ..Default::default()
            })
            .unwrap();
    }
    let raw = Connection::open(dir.index()).unwrap();
    raw.execute_batch("DROP INDEX idx_files_generated; ALTER TABLE files DROP COLUMN generated;")
        .unwrap();
    assert!(store
        .generated_paths_among(&["plain.ts"])
        .unwrap()
        .is_empty());
    assert_eq!(
        store.dominant_file().unwrap(),
        Some(DominantFileResult {
            file_path: "plain.ts".into(),
            edge_count: 40,
            next_edge_count: 25
        })
    );
    // A missing column is checked again, so a later migration's flag is observed, never negatively cached.
    raw.execute_batch("ALTER TABLE files ADD COLUMN generated INTEGER DEFAULT 0; UPDATE files SET generated=1 WHERE path='plain.ts';").unwrap();
    assert_eq!(
        store
            .generated_paths_among(&["plain.ts"])
            .unwrap()
            .into_iter()
            .collect::<Vec<_>>(),
        ["plain.ts"]
    );
    assert_eq!(
        store.dominant_file().unwrap().unwrap().file_path,
        "second.ts"
    );
}

#[test]
fn explore_reads_propagate_database_errors_instead_of_empty_answers() {
    let dir = TempDir::new("explore-read-error");
    let store = Store::open_writer(&dir.index()).unwrap();
    Connection::open(dir.index())
        .unwrap()
        .execute_batch("DROP TABLE nodes;")
        .unwrap();
    assert!(store
        .nodes_by_name_substring("x", &Default::default())
        .is_err());
    assert!(store.dominant_file().is_err());
}
