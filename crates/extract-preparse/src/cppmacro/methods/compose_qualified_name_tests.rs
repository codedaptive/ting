// codechi:test zut
use super::compose_qualified_name;

fn prefix(p: &[&str]) -> Vec<String> {
    p.iter().map(|s| s.to_string()).collect()
}

#[test]
fn prefixes_the_namespaces_and_anchors_a_respelled_receiver() {
    assert_eq!(compose_qualified_name(&[], "Descriptor", "name"), "Descriptor::name");
    assert_eq!(
        compose_qualified_name(&prefix(&["google", "protobuf"]), "Descriptor", "name"),
        "google::protobuf::Descriptor::name"
    );
    assert_eq!(
        compose_qualified_name(&prefix(&["google", "protobuf"]), "protobuf::internal::Set", "Has"),
        "google::protobuf::internal::Set::Has"
    );
    assert_eq!(compose_qualified_name(&prefix(&["a::b", "c"]), "a::X", "f"), "a::b::c::a::X::f");
    assert_eq!(compose_qualified_name(&prefix(&["ns"]), "ns::X", "f"), "ns::X::f");
}
