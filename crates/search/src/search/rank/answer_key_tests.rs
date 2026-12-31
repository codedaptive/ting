// codechi:test zut
use ::shared::{Language, Node, NodeKind};

use super::answer_key::answer_key;
use super::rank_fixture::{node, of_kind};

#[test]
fn answer_key_orders_every_field_without_using_id() {
    let rows: Vec<(&str, Node, Node)> = vec![
        ("path", node("z", "name", "a.rs"), node("a", "name", "b.rs")),
        ("path before start line", Node { start_line: 9, ..node("z", "name", "a.rs") }, Node { start_line: 1, ..node("a", "name", "b.rs") }),
        ("start line", node("z", "name", "same.rs"), Node { start_line: 2, ..node("a", "name", "same.rs") }),
        ("name", node("z", "alpha", "same.rs"), node("a", "beta", "same.rs")),
        ("kind", of_kind(NodeKind::Class, node("z", "name", "same.rs")), of_kind(NodeKind::Function, node("a", "name", "same.rs"))),
        ("qualified name", Node { qualified_name: "a".into(), ..node("z", "name", "same.rs") }, Node { qualified_name: "b".into(), ..node("a", "name", "same.rs") }),
        ("start column", node("z", "name", "same.rs"), Node { start_column: 1, ..node("a", "name", "same.rs") }),
        ("end line", node("z", "name", "same.rs"), Node { end_line: 3, ..node("a", "name", "same.rs") }),
        ("end column", node("z", "name", "same.rs"), Node { end_column: 1, ..node("a", "name", "same.rs") }),
        ("language", Node { language: Language::Python, ..node("z", "name", "same.rs") }, Node { language: Language::Rust, ..node("a", "name", "same.rs") }),
    ];
    for (field, first, second) in rows {
        let mut nodes = [second, first];
        nodes.sort_by(|a, b| answer_key(a).cmp(&answer_key(b)));
        assert_eq!([nodes[0].id.as_str(), nodes[1].id.as_str()], ["z", "a"], "{field}");
    }
    let (a, z) = (node("a", "name", "same.rs"), node("z", "name", "same.rs"));
    assert!(answer_key(&a) == answer_key(&z));
}
