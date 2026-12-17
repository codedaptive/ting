// codechi:test rit
use super::parent_path::parent_path;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn named(qualified: &str) -> Node {
    node(
        "n",
        NodeKind::Struct,
        "S",
        qualified,
        "A.swift",
        Language::Swift,
        1,
    )
}

#[test]
fn a_nested_type_has_its_scope_and_a_file_named_one_has_none() {
    assert_eq!(parent_path(&named("A::B::State")), Some("A::B"));
    assert_eq!(parent_path(&named("State")), None);
    assert_eq!(parent_path(&named("Sources/App/Home.swift::Home")), None);
    assert_eq!(parent_path(&named("Home.swift::Home")), None);
}
