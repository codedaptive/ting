// codechi:test rit
use super::declared_in::declared_in;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(file: &str, start: u32, end: u32) -> Node {
    let mut n = node(
        "n",
        NodeKind::Method,
        "m",
        "m",
        file,
        Language::Swift,
        start,
    );
    n.end_line = end;
    n
}

#[test]
fn inside_the_types_lines_in_its_file_only() {
    let ty = at("A.swift", 2, 10);
    assert!(declared_in(&at("A.swift", 3, 4), &ty));
    assert!(declared_in(&at("A.swift", 2, 10), &ty));
    assert!(!declared_in(&at("A.swift", 9, 11), &ty));
    assert!(!declared_in(&at("A.swift", 1, 3), &ty));
    assert!(!declared_in(&at("B.swift", 3, 4), &ty));
}
