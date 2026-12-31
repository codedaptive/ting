// codechi:test zit
//! Full-row SQLite oracle for accelerated readers, across table and kind-index native scan plans.

use crate::rows::node;
use crate::temp_dir::TempDir;
use rusqlite::{params_from_iter, types::Value, Connection};
use ::shared::NodeKind;
use ::store::NameSubstringOptions;
use ::store::Store;
use ::store::StoreBatch;

// Thousands of exact full-row SQL comparisons cover every pattern/filter/limit under two native plans.
#[test]
fn substring_index_matches_full_row_sql_for_each_filter_shape_and_native_plan() {
    let dir = TempDir::new("substring-index-oracle");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let kinds = [
        NodeKind::Function,
        NodeKind::Class,
        NodeKind::Method,
        NodeKind::Constant,
        NodeKind::Interface,
        NodeKind::Component,
        NodeKind::Variable,
        NodeKind::Struct,
        NodeKind::Union,
        NodeKind::Trait,
        NodeKind::Protocol,
        NodeKind::Enum,
        NodeKind::TypeAlias,
    ];
    let names = [
        "loadItem",
        "ItemLoad",
        "LOADITEM",
        "load_item",
        "loadXitem",
        "𝑥Item",
        "xItem",
        "Größe",
        "größe",
        "GRÖSSE",
        "État",
        "état",
        "Etat",
        "a.b",
        "a(b",
        "a[b",
        "a\\b",
        "a\nb",
    ];
    let mut nodes = Vec::new();
    for (k, kind) in kinds.iter().enumerate() {
        for (i, name) in names.iter().enumerate() {
            let mut n = node(
                &format!("{k}:{i}"),
                name,
                &format!("src/{}.ts", 9 - i % 10),
                (i % 3) as u32 + 1,
            );
            n.kind = *kind;
            nodes.push(n);
        }
    }
    writer
        .write_batch(&StoreBatch {
            nodes: &nodes,
            ..Default::default()
        })
        .unwrap();
    drop(writer);
    let raw = Connection::open(dir.index()).unwrap();
    for plan in ["index", "rowid"] {
        raw.execute_batch("ANALYZE").unwrap();
        // STAT4 histograms can override STAT1 selectivity; clear them when this SQLite build has them.
        let stat4: bool = raw
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_schema WHERE name='sqlite_stat4')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        if stat4 {
            raw.execute_batch("DELETE FROM sqlite_stat4 WHERE tbl='nodes'")
                .unwrap();
        }
        if plan == "index" {
            raw.execute_batch("DELETE FROM sqlite_stat1 WHERE tbl='nodes'")
                .unwrap();
        } else {
            // Retain every other index's real small-table estimate: absent statistics restore a 1,000-row floor.
            raw.execute_batch("DELETE FROM sqlite_stat1 WHERE idx='idx_nodes_kind'")
                .unwrap();
        }
        raw.execute(
            "INSERT INTO sqlite_stat1(tbl,idx,stat) VALUES ('nodes','idx_nodes_kind',?1)",
            [if plan == "index" {
                "562636 1001 3 1 1"
            } else {
                "234 234 1 1 1"
            }],
        )
        .unwrap();
        raw.execute_batch("ANALYZE sqlite_schema").unwrap();
        // Reopening ensures the reader and oracle load the same statistics.
        let reader = Store::open_reader(&dir.index()).unwrap();
        let detail: Vec<String> = raw.prepare("EXPLAIN QUERY PLAN SELECT nodes.* FROM nodes WHERE name LIKE '%Item%' AND kind IN ('function','method','component')")
            .unwrap().query_map([], |r| r.get(3)).unwrap().map(Result::unwrap).collect();
        assert!(
            detail.iter().any(|d| if plan == "index" {
                d.contains("USING INDEX idx_nodes_kind")
            } else {
                d == "SCAN nodes"
            }),
            "{plan}: {detail:?}"
        );
        let mut comparisons = 0;
        for filter in [
            vec![
                NodeKind::Class,
                NodeKind::Interface,
                NodeKind::Struct,
                NodeKind::Union,
                NodeKind::Trait,
                NodeKind::Protocol,
                NodeKind::Enum,
                NodeKind::TypeAlias,
            ],
            vec![NodeKind::Function, NodeKind::Method, NodeKind::Component],
            vec![
                NodeKind::Function,
                NodeKind::Method,
                NodeKind::Component,
                NodeKind::Variable,
                NodeKind::Constant,
            ],
            vec![NodeKind::Method],
            vec![NodeKind::Constant, NodeKind::Function],
            kinds.to_vec(),
            vec![NodeKind::Function, NodeKind::Constant, NodeKind::Function],
        ] {
            for word in [
                "Item",
                "item",
                "ITEM",
                "Loader",
                "Load",
                "load",
                "Item1",
                "Item1loader",
                "Loaditem",
                "Shape",
                "Oader",
                "O",
                "Load_item",
                "Item_",
                "_",
                "I_em",
                "Load_i",
                "Item_1",
                "Größe",
                "größe",
                "GRÖSSE",
                "État",
                "état",
                "Etat",
                "𝑥",
                "𝑥item",
                "Xitem",
                "Loud",
                "Missingword",
                "Item.",
                "Item(",
                "a_b",
                "a[b",
                "a\\b",
            ] {
                for exclude_prefix in [false, true] {
                    for limit in [-1, 0, 1, 7, 200] {
                        let options = NameSubstringOptions {
                            kinds: filter.clone(),
                            exclude_prefix,
                            limit,
                            ..Default::default()
                        };
                        let actual = reader.nodes_by_name_substring(word, &options).unwrap();
                        assert_eq!(
                            actual.iter().map(|h| h.node.id.clone()).collect::<Vec<_>>(),
                            oracle(&raw, word, &options),
                            "{plan} {word:?} {options:?}"
                        );
                        assert!(actual.iter().all(|h| h.score == 1.0));
                        comparisons += 1;
                    }
                }
            }
        }
        assert!(comparisons > 2000);
    }
}

fn oracle(raw: &Connection, word: &str, options: &NameSubstringOptions) -> Vec<String> {
    // nodes.* is essential: an id-only covering index can change equal-length ties.
    let mut sql = "SELECT nodes.*, 1.0 AS score FROM nodes WHERE name LIKE ?".to_string();
    let mut values = vec![Value::Text(format!("%{word}%"))];
    if options.exclude_prefix {
        sql.push_str(" AND name NOT LIKE ?");
        values.push(Value::Text(format!("{word}%")));
    }
    sql.push_str(&format!(
        " AND kind IN ({}) ORDER BY length(name) ASC LIMIT ?",
        vec!["?"; options.kinds.len()].join(",")
    ));
    values.extend(options.kinds.iter().map(|k| Value::Text(k.to_string())));
    values.push(Value::Integer(options.limit));
    raw.prepare(&sql)
        .unwrap()
        .query_map(params_from_iter(values), |r| r.get("id"))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}
