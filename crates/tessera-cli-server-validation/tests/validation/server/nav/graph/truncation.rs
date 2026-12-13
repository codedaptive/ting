use super::*;

pub(super) fn validation_callers_truncation_is_reported_in_json_and_text() {
    let p = &small();
    let complete = json(p, "callers", "target", &["--limit", "100"]);
    let total = array(&complete["callers"]).len();
    assert!(total > 2, "{complete}");
    assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(total), &json!(100), &json!(false)));
    let out = json(p, "callers", "target", &["--limit", "2"]);
    assert_eq!(array(&out["callers"]).len(), 2);
    assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(total), &json!(2), &json!(true)));
    let human = text(p, "callers", "target", &["--limit", "2"]);
    assert!(human.starts_with(&format!("\nCallers of \"target\" (2 of {total}):\n\n")), "{human}");
    assert!(human.ends_with(&format!("Showing 2 of {total}; pass --limit {total} to widen.\n")), "{human}");
}

pub(super) const SOURCE_HEAD: &str = "function source (typescript) — lib.ts:5\n";
/// The callees of `source` in the fork's order, worked out here rather than taken from a traversal: the fork reads
/// outgoing edges `ORDER BY kind, target, line, col` (`queries.ts:2652`), all three edges are `calls`, so they come
/// in order of the target's node id as SQLite sorts TEXT (bytewise, as Rust's `str` ordering is). The ids are the
/// index's own rows (`Store::nodes_by_name`).
fn source_callees() -> Vec<Node> {
    let store = Store::open_reader(&database_path(&small().repo())).unwrap();
    let mut nodes: Vec<Node> = ["helperA", "helperB", "helperC"]
        .iter()
        .map(|name| {
            let rows = store.nodes_by_name(name).unwrap();
            assert_eq!(rows.len(), 1, "{name}: {rows:?}");
            rows.into_iter().next().unwrap()
        })
        .collect();
    store.close().unwrap();
    nodes.sort_by(|a, b| a.id.as_bytes().cmp(b.id.as_bytes()));
    nodes
}

/// The names of the first `n` callees of `source`.
pub(super) fn callee_names(n: usize) -> Vec<String> {
    source_callees().into_iter().take(n).map(|c| c.name).collect()
}

/// The text rows of the first `n` callees of `source`.
pub(super) fn callee_rows(n: usize) -> String {
    source_callees()
        .iter()
        .take(n)
        .map(|c| format!("function    {}\n  lib.ts:{}\n\n", c.name, c.start_line))
        .collect()
}

pub(super) fn validation_callees_truncation_is_reported_in_json_and_text() {
    let p = &small();
    let out = json(p, "callees", "source", &["--limit", "2"]);
    assert_eq!(names(&out["callees"]), callee_names(2));
    assert_eq!((&out["total"], &out["limit"], &out["truncated"]), (&json!(3), &json!(2), &json!(true)));
    assert_eq!(
        text(p, "callees", "source", &["--limit", "2"]),
        format!("\nCallees of \"source\" (2 of 3):\n\n{SOURCE_HEAD}{}Showing 2 of 3; pass --limit 3 to widen.\n", callee_rows(2))
    );
    let complete = json(p, "callees", "source", &["--limit", "100"]);
    assert_eq!((&complete["total"], &complete["limit"], &complete["truncated"]), (&json!(3), &json!(100), &json!(false)));
    let ids: Vec<&str> = array(&complete["definitions"][0]["callees"]).iter().map(|n| n["id"].as_str().unwrap()).collect();
    assert_eq!(ids, source_callees().iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), "by target id, bytewise");
    assert_text(
        p, "callees", "source", &[],
        &format!("\nCallees of \"source\" (3):\n\n{SOURCE_HEAD}{}", callee_rows(3)),
    );
}

pub(super) fn validation_callers_text_lists_each_site_caps_and_marks_recursion() {
    let p = &call_sites();
    let mut rows = vec![
        (def(p, "target", "sites.ts").id, "function    target (calls itself)\n  sites.ts:2\n\n"),
        (def(p, "multi", "sites.ts").id, "function    multi\n  sites.ts:5, 6, 7\n\n"),
        (def(p, "many", "sites.ts").id, "function    many\n  sites.ts:10, 11, 12, 13, 14, 15, 16, 17, 18, 19, +2 more\n\n"),
    ];
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    let expected = format!("\nCallers of \"target\" (3):\n\nfunction target (typescript) — sites.ts:1\n{}", rows.iter().map(|row| row.1).collect::<String>());
    assert_text(p, "callers", "target", &[], &expected);
}

pub(super) fn validation_callees_text_uses_declaration_line_not_call_sites() {
    assert_text(
        &call_sites(), "callees", "many", &[],
        "\nCallees of \"many\" (1):\n\nfunction many (typescript) — sites.ts:9\n\
         function    target\n  sites.ts:1\n\n",
    );
}

pub(super) fn validation_call_site_json_lists_uncapped_lines_recursion_and_definition_edges() {
    let p = &call_sites();
    let out = json(p, "callers", "target", &[]);
    for list in [&out["definitions"][0]["callers"], &out["callers"]] {
        for (name, lines, recursive) in [("multi", json!([5, 6, 7]), false), ("many", json!((10..=21).collect::<Vec<_>>()), false), ("target", json!([2]), true)] {
            let row = array(list).iter().find(|row| row["name"] == name).unwrap();
            assert_eq!((&row["lines"], &row["recursive"]), (&lines, &json!(recursive)), "{name}");
            assert!(row.get("edges").is_none());
        }
    }
    let edges = array(&out["definitions"][0]["edges"]);
    assert_eq!(edges.len(), 16);
    let mut lines: Vec<u64> = edges.iter().map(|edge| edge["line"].as_u64().unwrap()).collect();
    lines.sort_unstable();
    assert_eq!(lines, [vec![2, 5, 6, 7], (10..=21).collect()].concat());
    let callees = json(p, "callees", "many", &[]);
    assert_eq!(callees["callees"][0]["lines"], json!((10..=21).collect::<Vec<_>>()));
    assert_eq!(callees["callees"][0]["recursive"], false);
    assert!(callees["callees"][0].get("edges").is_none());
}
