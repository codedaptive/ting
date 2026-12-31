// codechi:test rit
use super::{route_node::route_node, source_site::source_site};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
fn zut_references_are_anchored_to_the_route_not_the_body_call() {
    let route = route_node("routes.swift", "\napp.get", 1..8, "GET", "/", 0);
    let reference = source_site(&route, "Greeter.audit".into(), EdgeKind::Calls);
    assert_eq!(reference.from_node_id, route.id);
    assert_eq!(reference.reference_name, "Greeter.audit");
    assert_eq!(
        reference.reference_kind,
        ReferenceKind::Edge(EdgeKind::Calls)
    );
    assert_eq!((reference.line, reference.column), (2, 0));
    assert_eq!(reference.file_path, "routes.swift");
    assert_eq!(reference.language, Language::Swift);
    assert_eq!(reference.candidates, None);
}
