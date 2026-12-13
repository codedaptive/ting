use std::collections::BTreeSet;
use tool_orphans_parse::parse_swift;
fn requirements(source: &str) -> BTreeSet<String> {
    parse_swift(source).unwrap().decls.into_values().flatten().find_map(|d| d.requirements).unwrap()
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
