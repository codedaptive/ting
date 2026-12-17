// codechi:test rit
use super::nearest_swift_members::nearest_swift_members;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn at(id: &str, kind: NodeKind, qualified: &str) -> Node {
    node(id, kind, "cancel", qualified, "A.swift", Language::Swift, 1)
}

#[test]
fn the_types_own_member_beats_its_superclass_and_a_free_function_stays() {
    let hierarchy = vec![("Download".to_string(), 0), ("Request".to_string(), 1)];
    let own = at("1", NodeKind::Method, "Download::cancel");
    let base = at("2", NodeKind::Method, "Request::cancel");
    let free = at("3", NodeKind::Function, "cancel");
    let kept: Vec<String> = nearest_swift_members(vec![own, base, free], &hierarchy)
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(kept, ["1", "3"]);
}

#[test]
fn one_member_in_reach_keeps_every_candidate() {
    let hierarchy = vec![("Request".to_string(), 1)];
    let base = at("2", NodeKind::Method, "Request::cancel");
    let other = at("4", NodeKind::Method, "Other::cancel");
    assert_eq!(
        nearest_swift_members(vec![base, other], &hierarchy).len(),
        2
    );
}
