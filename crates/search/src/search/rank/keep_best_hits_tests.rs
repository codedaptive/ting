// codechi:test zut
use ::shared::{Node, NodeKind};

use super::keep_best_hits::keep_best_hits;
use super::rank_fixture::{node, of_kind};
use super::SearchResult;

fn permutations(items: &mut [SearchResult], start: usize, output: &mut Vec<Vec<SearchResult>>) {
    if start == items.len() {
        output.push(items.to_vec());
        return;
    }
    for index in start..items.len() {
        items.swap(start, index);
        permutations(items, start + 1, output);
        items.swap(start, index);
    }
}

#[test]
fn keep_best_hits_keeps_the_same_set_whatever_the_input_order() {
    let rows: Vec<(&str, Node, Node, [&str; 2])> = vec![
        (
            "file path",
            Node { qualified_name: "z".into(), ..node("m-keep", "name", "a.rs") },
            Node { qualified_name: "a".into(), ..node("a-drop", "name", "b.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "start line",
            node("m-keep", "name", "same.rs"),
            Node { start_line: 2, ..node("a-drop", "name", "same.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "name",
            Node { qualified_name: "z".into(), ..node("m-keep", "alpha", "same.rs") },
            Node { qualified_name: "a".into(), ..node("a-drop", "beta", "same.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "kind",
            of_kind(NodeKind::Class, node("m-keep", "name", "same.rs")),
            of_kind(NodeKind::Function, node("a-drop", "name", "same.rs")),
            ["z-high", "m-keep"],
        ),
        (
            "qualified name",
            Node { qualified_name: "a".into(), ..node("m-keep", "name", "same.rs") },
            Node { qualified_name: "b".into(), ..node("a-drop", "name", "same.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "start column",
            node("m-keep", "name", "same.rs"),
            Node { start_column: 1, ..node("a-drop", "name", "same.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "end line",
            node("m-keep", "name", "same.rs"),
            Node { end_line: 3, ..node("a-drop", "name", "same.rs") },
            ["z-high", "m-keep"],
        ),
        (
            "end column",
            node("m-keep", "name", "same.rs"),
            Node { end_column: 1, ..node("a-drop", "name", "same.rs") },
            ["z-high", "m-keep"],
        ),
    ];

    for (name, kept, dropped, expected) in rows {
        let mut hits = vec![
            SearchResult { node: node("z-high", "high", "z.rs"), score: 2.0 },
            SearchResult { node: kept, score: 1.0 },
            SearchResult { node: dropped, score: 1.0 },
        ];
        let mut orders = Vec::new();
        permutations(&mut hits, 0, &mut orders);
        for mut order in orders {
            let permutation: Vec<String> = order.iter().map(|hit| hit.node.id.clone()).collect();
            keep_best_hits(&mut order, 2);
            let ids: Vec<&str> = order.iter().map(|hit| hit.node.id.as_str()).collect();
            assert_eq!(ids, expected, "row {name}, permutation {permutation:?}");
        }
    }
}
