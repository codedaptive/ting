use crate::rows::{call, file, node};
use crate::temp_dir::TempDir;
use graph_data::{DominantFileResult, NameSubstringOptions, StoreBatch};
use rusqlite::{params_from_iter, types::Value, Connection};
use shared_model::{Language, NodeKind};
use store_handle::Store;
#[test]
fn substring_matches_sql_scan_ties_filters_and_wildcards_across_commits() {
    let dir = TempDir::new("names");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    let raw = Connection::open(dir.index()).unwrap();
    for (i, name) in
        ["zSearch", "aSearch", "SearchZ", "xSéarch", "xSÉarch", "xS_", "éSearch", "a\0Search"].iter().enumerate()
    {
        let mut n = node(&format!("n{i}"), name, &format!("f{}.ts", 9 - i), 1);
        if i % 2 == 0 {
            n.kind = NodeKind::Function;
        }
        if i % 3 == 0 {
            n.language = Language::Typescript;
        }
        writer.write_batch(&StoreBatch { nodes: &[n], ..Default::default() }).unwrap();
        for (text, options) in [
            ("search", NameSubstringOptions::default()),
            (
                "Search",
                NameSubstringOptions {
                    kinds: vec![NodeKind::Method, NodeKind::Function],
                    exclude_prefix: true,
                    limit: 2,
                    ..Default::default()
                },
            ),
            ("Séarch", NameSubstringOptions { limit: -1, ..Default::default() }),
            ("S_%", NameSubstringOptions { languages: vec![Language::Rust], ..Default::default() }),
        ] {
            let hits = reader.nodes_by_name_substring(text, &options).unwrap();
            assert_eq!(
                hits.into_iter().map(|h| h.node.id).collect::<Vec<_>>(),
                substring_oracle(&raw, text, &options),
                "{name} {text}"
            );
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
        ("kind", options.kinds.iter().map(ToString::to_string).collect::<Vec<_>>()),
        ("language", options.languages.iter().map(ToString::to_string).collect()),
    ] {
        if !terms.is_empty() {
            sql.push_str(&format!(" AND {column} IN ({})", vec!["?"; terms.len()].join(",")));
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
fn dominant_file_excludes_generated_files_and_keeps_a_runner_up_below_the_floor() {
    let dir = TempDir::new("dominant");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    assert_eq!(reader.dominant_file().unwrap(), None);
    for (path, count, generated) in
        [("a.rs", 19, false), ("b.rs", 36, true), ("tests/c.rs", 40, false), ("d.rs", 20, false)]
    {
        let a = format!("{path}#a");
        let b = format!("{path}#b");
        let nodes = [node(&a, "a", path, 1), node(&b, "b", path, 2)];
        let mut record = file(path, "h");
        record.generated = Some(generated);
        let edges = (1..=count).map(|line| call(&a, &b, Some(line))).collect::<Vec<_>>();
        writer
            .write_batch(&StoreBatch { files: &[record], nodes: &nodes, edges: &edges, ..Default::default() })
            .unwrap();
    }
    assert_eq!(
        reader.dominant_file().unwrap(),
        Some(DominantFileResult { file_path: "d.rs".into(), edge_count: 20, next_edge_count: 19 })
    );
    writer.delete_file_rows("d.rs").unwrap();
    assert_eq!(reader.dominant_file().unwrap(), None);
}

#[test]
fn explore_reads_propagate_database_errors_instead_of_empty_answers() {
    let dir = TempDir::new("explore-read-error");
    let store = Store::open_writer(&dir.index()).unwrap();
    Connection::open(dir.index()).unwrap().execute_batch("DROP TABLE nodes").unwrap();
    assert!(store.nodes_by_name_substring("x", &Default::default()).is_err());
    assert!(store.dominant_file().is_err());
}
