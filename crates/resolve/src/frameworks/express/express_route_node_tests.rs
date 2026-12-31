// codechi:test zut
use super::express_route_node::express_route_node;
use ::shared::{Language, NodeKind};

#[test]
fn zut_express_route_node_stamps_the_given_time() {
    let node = express_route_node("src/app.ts", 7, "delete", "/users/:id", 23, Language::Typescript, 1_234_567);
    assert_eq!(node.updated_at, 1_234_567);
}

// Fork express.ts:214-226,252-264.
#[test]
fn zut_route_identity_span_and_language() {
    let n = express_route_node("src/app.ts", 7, "delete", "/users/:id", 23, Language::Typescript, 0);
    assert_eq!(n.id, "route:src/app.ts:7:DELETE:/users/:id");
    assert_eq!(n.kind, NodeKind::Route);
    assert_eq!(n.name, "DELETE /users/:id");
    assert_eq!(n.qualified_name, "src/app.ts::DELETE:/users/:id");
    assert_eq!(n.file_path, "src/app.ts");
    assert_eq!(n.language, Language::Typescript);
    assert_eq!((n.start_line, n.end_line, n.start_column, n.end_column), (7, 7, 0, 23));
}
