// codechi:test rit
use std::collections::BTreeSet;

use extract_base::swift::SwiftExtractor;

use super::parse_tree::parse_tree;
use super::swift_protocol_requirements::swift_protocol_requirements;

fn requirements(source: &str) -> BTreeSet<String> {
    let tree = parse_tree(&SwiftExtractor, source).unwrap();
    let protocol = tree.root_node().named_child(0).unwrap();
    let body = protocol.child_by_field_name("body").unwrap();
    swift_protocol_requirements(body, source)
}

#[test]
fn rit_every_requirement_kind_is_named() {
    let found = requirements(
        "protocol P {\n    func run(x: Int)\n    init(seed: Int)\n    var count: Int { get set }\n    subscript(i: Int) -> Int { get }\n}\n",
    );
    let expected = BTreeSet::from(["count".to_string(), "init".to_string(), "run".to_string(), "subscript".to_string()]);
    assert_eq!(found, expected);
}

#[test]
fn rit_an_empty_protocol_has_no_requirements() {
    assert!(requirements("protocol Empty {}\n").is_empty());
}

#[test]
fn rit_associated_types_are_not_requirements() {
    let found = requirements("protocol Box {\n    associatedtype Item\n    func open()\n}\n");
    assert_eq!(found, BTreeSet::from(["open".to_string()]));
}
