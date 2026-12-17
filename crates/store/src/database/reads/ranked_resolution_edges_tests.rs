// codechi:test zit
use std::collections::HashMap;

use ::shared::{EdgeKind, Language};

use super::ranked_resolution_edges::ranked_resolution_edges;
use crate::database::test_store::edge;

/// Targets `t1` (alpha, position 1), `t2` (alpha, position 0) and `t3` (beta, position 0); edges by id: 5 `s -> t1`
/// calls, 2 `s -> t2` calls, 9 `s -> t2` references, 1 `s -> t2` calls, 4 `u -> t3` calls (source `u` has no entry,
/// so it counts but is never returned) and 7 `s -> t3` calls. `s` is in s.ts.
#[test]
fn ranked_resolution_edges_counts_keeps_and_orders_the_target_name_edges() {
    let targets: HashMap<String, (String, i64)> = HashMap::from([
        ("t1".into(), ("alpha".into(), 1)),
        ("t2".into(), ("alpha".into(), 0)),
        ("t3".into(), ("beta".into(), 0)),
    ]);
    let edges = vec![
        (5, edge("s", "t1", EdgeKind::Calls, Some(1))),
        (2, edge("s", "t2", EdgeKind::Calls, Some(2))),
        (9, edge("s", "t2", EdgeKind::References, Some(3))),
        (1, edge("s", "t2", EdgeKind::Calls, Some(4))),
        (4, edge("u", "t3", EdgeKind::Calls, Some(5))),
        (7, edge("s", "t3", EdgeKind::Calls, Some(6))),
    ];
    let cases: [(&[&str], usize, Option<i64>, &[i64]); 5] = [
        (&["beta", "alpha"], 10, None, &[1, 2, 9, 5, 7]),
        (&["beta", "alpha"], 2, None, &[7]),
        (&["beta", "alpha"], 2, Some(4), &[1, 2, 9, 5, 7]),
        (&["beta", "alpha"], 1, Some(4), &[7]),
        (&["beta"], 10, None, &[7]),
    ];
    for (names, ceiling, watermark, expected) in cases {
        let found = ranked_resolution_edges(names, ceiling, watermark, &targets, edges.clone(), |_| {
            Ok(HashMap::from([("s".to_owned(), ("s.ts".to_owned(), Language::Typescript))]))
        })
        .unwrap();
        let ids: Vec<i64> = found.iter().map(|e| e.edge_id).collect();
        assert_eq!(ids, expected, "{names:?} ceiling {ceiling} watermark {watermark:?}");
        assert!(found.iter().all(|e| e.source_file_path == "s.ts" && e.source_language == Language::Typescript));
    }
}
