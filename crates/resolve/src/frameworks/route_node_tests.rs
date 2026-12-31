// codechi:test zut
use super::route_node::route_node;

#[test]
fn zut_route_node_stamps_the_given_time() {
    let node = route_node("routes.swift", "app.get", 0..7, "GET", "/", 1_234_567);
    assert_eq!(node.updated_at, 1_234_567);
}

#[test]
fn zut_route_identity_and_utf16_width_use_original_unblanked_source() {
    let source = "// preceding\napp.get(\"🙂\", /* 🦀 */ use: hello)\n";
    let start = source.find("app.get").unwrap();
    let end = source.find("hello").unwrap() + "hello".len();
    let node = route_node("routes.swift", source, start..end, "GET", "/🙂", 0);
    assert_eq!(node.id, "route:routes.swift:2:GET:/🙂");
    assert_eq!(node.qualified_name, "routes.swift::route:/🙂");
    assert_eq!(
        (node.start_line, node.end_line, node.start_column),
        (2, 2, 0)
    );
    assert_eq!(
        node.end_column,
        u32::try_from(source[start..end].encode_utf16().count()).unwrap()
    );
}
