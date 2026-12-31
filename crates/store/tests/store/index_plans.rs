// codechi:test zit
use rusqlite::{params_from_iter, Connection, ToSql};
use store::{Store, StoreBatch};

use crate::rows::{call, node, reference};
use crate::temp_dir::TempDir;

#[test]
fn index_plans() {
    let dir = TempDir::new("index-plans");
    let fresh_path = dir.join("fresh.db");
    let fresh = Store::open_writer(&fresh_path).unwrap();
    let nodes = [node("c", "C", "c.rs", 1), node("d", "D", "d.rs", 1)];
    let edges = [call("c", "d", Some(1)), call("d", "c", Some(2))];
    let references = [reference("c", "store.get", "c.rs"), reference("d", "run", "d.rs")];
    fresh.write_batch(&StoreBatch {
        nodes: &nodes,
        edges: &edges,
        references: &references,
        ..StoreBatch::default()
    }).unwrap();

    let cases: Vec<(&str, &str, Vec<&dyn ToSql>, &str)> = vec![
        (
            "edges_out",
            "SELECT * FROM \"edges\" WHERE source = ? ORDER BY kind, target, line, col",
            vec![&"c"],
            "sqlite_autoindex_edges_1",
        ),
        (
            "edges_out kinds",
            "SELECT * FROM \"edges\" WHERE source = ? AND kind IN (?, ?) ORDER BY kind, target, line, col",
            vec![&"c", &"calls", &"imports"],
            "sqlite_autoindex_edges_1",
        ),
        (
            "edges_out_of",
            "SELECT * FROM \"edges\" WHERE source IN (?, ?) ORDER BY source, kind, id",
            vec![&"c", &"d"],
            "sqlite_autoindex_edges_1",
        ),
        (
            "edges_in",
            "SELECT * FROM \"edges\" WHERE target = ? ORDER BY kind, source, line, col",
            vec![&"d"],
            "idx_edges_target_kind",
        ),
        (
            "edges_into",
            "SELECT * FROM \"edges\" WHERE target IN (?, ?) ORDER BY target, kind, id",
            vec![&"c", &"d"],
            "idx_edges_target_kind",
        ),
        (
            "imports_into",
            "SELECT source, metadata FROM \"edges\" WHERE target = ? AND kind = ?",
            vec![&"d", &"imports"],
            "idx_edges_target_kind",
        ),
        (
            "edges_of_kind",
            "SELECT * FROM \"edges\" WHERE kind IN (?) ORDER BY id",
            vec![&"calls"],
            "idx_edges_kind",
        ),
        (
            "edge_kind_counts",
            "SELECT COUNT(*) FROM \"edges\" WHERE kind = ?",
            vec![&"calls"],
            "idx_edges_kind",
        ),
        (
            "distinct_node_names",
            "SELECT \"name\" FROM \"nodes\" ORDER BY \"name\" ASC",
            vec![],
            "idx_nodes_name",
        ),
        (
            "resolution_edges_through / by_source_language",
            "SELECT * FROM \"edges\" WHERE source IN (?, ?) AND kind != ? AND (provenance IS NULL OR provenance != ?)",
            vec![&"c", &"d", &"contains", &"heuristic"],
            "sqlite_autoindex_edges_1",
        ),
        (
            "delete edges source",
            "SELECT * FROM \"edges\" WHERE source IN (?, ?)",
            vec![&"c", &"d"],
            "sqlite_autoindex_edges_1",
        ),
        (
            "delete edges target",
            "SELECT * FROM \"edges\" WHERE target IN (?, ?)",
            vec![&"c", &"d"],
            "idx_edges_target_kind",
        ),
        (
            "delete unresolved source",
            "SELECT * FROM \"unresolved_refs\" WHERE from_node_id IN (?, ?)",
            vec![&"c", &"d"],
            "idx_unresolved_from_name",
        ),
        (
            "pending_references_after",
            "SELECT * FROM \"unresolved_refs\" WHERE status = ? AND id > ? ORDER BY id LIMIT 20",
            vec![&"pending", &0_i64],
            "idx_unresolved_pending_id",
        ),
        (
            "pending prerequisites",
            "SELECT * FROM \"unresolved_refs\" WHERE status = ? AND id > ? AND reference_kind IN (?, ?, ?) ORDER BY id LIMIT 20",
            vec![&"pending", &0_i64, &"imports", &"extends", &"implements"],
            "idx_unresolved_pending_id",
        ),
        (
            "pending non-prerequisites",
            "SELECT * FROM \"unresolved_refs\" WHERE status = ? AND id > ? AND NOT (reference_kind IN (?, ?, ?)) ORDER BY id LIMIT 20",
            vec![&"pending", &0_i64, &"imports", &"extends", &"implements"],
            "idx_unresolved_pending_id",
        ),
        (
            "pending count",
            "SELECT COUNT(*) FROM \"unresolved_refs\" WHERE status = ?",
            vec![&"pending"],
            "idx_unresolved_pending_id",
        ),
        (
            "pending_references_in_files_after",
            "SELECT * FROM \"unresolved_refs\" WHERE status = ? AND file_path IN (?, ?) AND id > ? ORDER BY id LIMIT 20",
            vec![&"pending", &"a.rs", &"b.rs", &0_i64],
            "idx_unresolved_file_path",
        ),
        (
            "failed_references_by_tail",
            "SELECT * FROM \"unresolved_refs\" WHERE name_tail IN (?, ?) AND status = ? ORDER BY name_tail, id",
            vec![&"get", &"run", &"failed"],
            "idx_unresolved_failed_tail",
        ),
        (
            "failed_references_by_full_name",
            "SELECT * FROM \"unresolved_refs\" WHERE reference_name IN (?, ?) AND status = ? ORDER BY reference_name, id",
            vec![&"store.get", &"run", &"failed"],
            "idx_unresolved_name",
        ),
        (
            "references_from",
            "SELECT * FROM \"unresolved_refs\" WHERE from_node_id = ? AND reference_kind IN (?) ORDER BY reference_name, id",
            vec![&"c", &"calls"],
            "idx_unresolved_from_name",
        ),
        (
            "references_from_nodes",
            "SELECT * FROM \"unresolved_refs\" WHERE from_node_id IN (?, ?) AND reference_kind IN (?) ORDER BY from_node_id, reference_name, id",
            vec![&"c", &"d", &"calls"],
            "idx_unresolved_from_name",
        ),
        (
            "failed_references_from_nodes",
            "SELECT * FROM \"unresolved_refs\" WHERE from_node_id IN (?, ?) AND reference_kind IN (?) AND status = ? ORDER BY from_node_id, id",
            vec![&"c", &"d", &"calls", &"failed"],
            "idx_unresolved_from_name",
        ),
        (
            "retryable module whole-name",
            "SELECT id, reference_name, reference_name FROM \"unresolved_refs\" WHERE status = ? AND module_parked = ? AND reference_name IN (?, ?)",
            vec![&"failed", &1_i64, &"store", &"store.get"],
            "idx_unresolved_failed_module_name",
        ),
        (
            "retryable module member",
            "SELECT id, reference_name, member_tail FROM \"unresolved_refs\" WHERE status = ? AND module_parked = ? AND member_tail IN (?, ?)",
            vec![&"failed", &1_i64, &"get", &"put"],
            "idx_unresolved_failed_module_member",
        ),
        (
            "retryable receiver range",
            "SELECT id FROM \"unresolved_refs\" WHERE status = ? AND module_parked = ? AND reference_name >= ? AND reference_name < ? LIMIT 21",
            vec![&"failed", &1_i64, &"store.", &"store/"],
            "idx_unresolved_failed_module_name",
        ),
    ];
    let mut failures = Vec::new();
    let db = Connection::open(&fresh_path).unwrap();
    let indexes: Vec<String> = db.prepare("SELECT name FROM sqlite_master WHERE type = 'index' AND tbl_name = 'edges' ORDER BY name").unwrap()
        .query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
    let expected = [
        "idx_edges_kind", "idx_edges_ref_member_tail", "idx_edges_ref_name", "idx_edges_ref_name_tail",
        "idx_edges_target_kind", "sqlite_autoindex_edges_1",
    ];
    if indexes != expected {
        failures.push(format!("fresh edges index set: expected {expected:?}, got {indexes:?}"));
    }
    let edge_index_list: Vec<(String, i64)> = db.prepare("PRAGMA index_list(edges)").unwrap()
        .query_map([], |row| Ok((row.get(1)?, row.get(4)?))).unwrap().map(Result::unwrap).collect();
    for (name, columns, partial) in [
        ("idx_edges_target_kind", &["target", "kind"][..], 0),
        ("idx_edges_kind", &["kind"][..], 0),
        ("idx_edges_ref_name", &["ref_name"][..], 1),
        ("idx_edges_ref_name_tail", &["ref_name_tail"][..], 1),
        ("idx_edges_ref_member_tail", &["ref_member_tail"][..], 1),
    ] {
        let actual: Vec<String> = db.prepare(&format!("PRAGMA index_info({name})")).unwrap()
            .query_map([], |row| row.get(2)).unwrap().map(Result::unwrap).collect();
        if actual != columns {
            failures.push(format!("{name} columns: expected {columns:?}, got {actual:?}"));
        }
        let actual_partial = edge_index_list.iter().find(|(index, _)| index == name).map(|(_, partial)| *partial);
        if actual_partial != Some(partial) {
            failures.push(format!("{name} partial: expected {partial}, got {actual_partial:?}"));
        }
    }
    for (label, sql, params, index) in &cases {
        let details: Vec<String> = db.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap()
            .query_map(params_from_iter(params.iter()), |row| row.get(3)).unwrap()
            .map(Result::unwrap).collect();
        let found = details.iter().any(|detail| {
            let words: Vec<_> = detail.split_whitespace().collect();
            words.windows(3).any(|w| w == ["USING", "INDEX", index])
                || words.windows(4).any(|w| w == ["USING", "COVERING", "INDEX", index])
        });
        if found {
            eprintln!("PASS fresh: {label} uses {index}");
        } else {
            failures.push(format!("fresh {label}: expected {index}, got {details:?}"));
        }
    }
    assert!(failures.is_empty(), "index plan failures:\n{}", failures.join("\n"));
}
