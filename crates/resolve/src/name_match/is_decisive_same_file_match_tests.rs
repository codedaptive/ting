// codechi:test rit
//! A lone same-file definition is decisive; a sibling class's method or the caller itself is not.

use super::is_decisive_same_file_match::is_decisive_same_file_match;
use ::resolve_base::test_support::context_of;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn r(from: &str) -> ::resolve_base::types::UnresolvedRef {
    uref(
        from,
        "go",
        EdgeKind::Calls.into(),
        "m.py",
        Language::Python,
        9,
    )
}

fn at(id: &str, kind: NodeKind, qualified: &str, file: &str) -> Node {
    node(id, kind, "go", qualified, file, Language::Python, 1)
}

fn decisive(best: &Node, from: &str, others: &[&Node], nodes: Vec<Node>) -> bool {
    let mut all: Vec<&Node> = vec![best];
    all.extend(others);
    is_decisive_same_file_match(best, &r(from), &all, &context_of(nodes))
}

#[test]
fn a_lone_top_level_function_in_the_file_is_decisive() {
    let best = at("f", NodeKind::Function, "m.py::go", "m.py");
    let other = at("g", NodeKind::Function, "n.py::go", "n.py");
    assert!(decisive(&best, "caller", &[&other], vec![best.clone()]));
}

#[test]
fn another_file_the_caller_itself_or_a_second_same_file_candidate_is_not() {
    let best = at("f", NodeKind::Function, "m.py::go", "m.py");
    let elsewhere = at("e", NodeKind::Function, "n.py::go", "n.py");
    assert!(!decisive(&elsewhere, "caller", &[&best], vec![]));
    assert!(!decisive(&best, "f", &[], vec![]));
    let second = at("s", NodeKind::Function, "m.py::go2", "m.py");
    assert!(!decisive(&best, "caller", &[&second], vec![]));
}

#[test]
fn a_method_is_decisive_only_for_a_caller_inside_its_owner() {
    let method = at("mm", NodeKind::Method, "m.py::Box::go", "m.py");
    let inside = at("in", NodeKind::Method, "m.py::Box::run", "m.py");
    let sibling = at("sib", NodeKind::Method, "m.py::Other::run", "m.py");
    assert!(decisive(&method, "in", &[], vec![inside, sibling.clone()]));
    assert!(!decisive(&method, "sib", &[], vec![sibling]));
}

#[test]
fn a_function_nested_in_a_function_is_decisive() {
    let outer = at("o", NodeKind::Function, "m.py::outer", "m.py");
    let inner = at("i", NodeKind::Function, "m.py::outer::go", "m.py");
    assert!(decisive(&inner, "caller", &[], vec![outer, inner.clone()]));
}
