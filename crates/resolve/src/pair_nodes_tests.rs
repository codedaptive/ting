// codechi:test zut
use crate::pair_nodes;
use super::definition_reach_tests::node;
use ::shared::{Language, Node, NodeKind};
use std::collections::HashMap;

pub(super) fn item(id: &str, name: &str, qualified: &str, signature: Option<&str>, line: u32) -> Node {
    let mut n = node("f.rs", name, NodeKind::Function, Language::Rust);
    n.id = id.into();
    n.qualified_name = qualified.into();
    n.signature = signature.map(str::to_owned);
    n.start_line = line;
    n
}

#[test]
fn zut_pair_nodes() {
    let rows = [
        ("name and line shift", vec![item("old-a", "a", "a", None, 1), item("old-gone", "gone", "gone", None, 5)], vec![item("new-a", "a", "a", None, 9)], vec![("old-a", "new-a")]),
        ("qualified names", vec![item("old-x", "run", "X::run", None, 1), item("old-y", "run", "Y::run", None, 5)], vec![item("new-y", "run", "Y::run", None, 5), item("new-x", "run", "X::run", None, 20)], vec![("old-x", "new-x"), ("old-y", "new-y")]),
        ("signatures", vec![item("old-a", "f", "f", Some("f(a)"), 1), item("old-b", "f", "f", Some("f(b)"), 5)], vec![item("new-b", "f", "f", Some("f(b)"), 1), item("new-a", "f", "f", Some("f(a)"), 5)], vec![("old-a", "new-a"), ("old-b", "new-b")]),
        ("equal twins by position", vec![item("o1", "f", "f", None, 1), item("o2", "f", "f", None, 5)], vec![item("n2", "f", "f", None, 8), item("n1", "f", "f", None, 2)], vec![("o1", "n1"), ("o2", "n2")]),
        ("unequal twins unpaired", vec![item("o1", "f", "f", None, 1), item("o2", "f", "f", None, 5)], vec![item("n2", "f", "f", None, 8)], vec![]),
    ];
    let mut failures = Vec::new();
    for (name, before, after, expected) in rows {
        let got = pair_nodes(&before, &after);
        let expected: HashMap<String, String> = expected.into_iter().map(|(a, b)| (a.into(), b.into())).collect();
        if got != expected { failures.push(format!("{name}: got {got:?}, expected {expected:?}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
