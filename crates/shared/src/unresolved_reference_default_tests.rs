// codechi:test zut
use super::{EdgeKind, ReferenceKind, UnresolvedReference};

#[test]
fn default_is_empty_and_fills_unnamed_fields() {
    let empty = UnresolvedReference {
        from_node_id: "".into(),
        reference_name: "".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
        line: 0,
        column: 0,
        file_path: None,
        language: None,
        candidates: None,
        row_id: None,
    };
    assert_eq!(UnresolvedReference::default(), empty);
    assert_eq!(
        UnresolvedReference {
            reference_name: "helper".into(),
            line: 7,
            ..Default::default()
        },
        UnresolvedReference {
            reference_name: "helper".into(),
            line: 7,
            ..empty
        }
    );
}
