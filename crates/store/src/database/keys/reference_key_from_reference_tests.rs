// codechi:test rit
use std::collections::HashSet;
use ::shared::{EdgeKind, ReferenceKind};
use crate::database::test_store::reference;
use crate::ReferenceKey;

#[test]
fn maps_reference_coordinates_and_discards_non_key_fields() {
    let mut input = reference("caller", "util.go", "first.ts");
    input.reference_kind = ReferenceKind::Edge(EdgeKind::References);
    input.line = 17;
    input.column = 23;
    input.row_id = Some(42);
    input.candidates = Some(vec!["candidate".into()]);
    let key = ReferenceKey::from(&input);
    assert_eq!(key, ReferenceKey {
        from_node_id: "caller".into(), reference_name: "util.go".into(),
        reference_kind: ReferenceKind::Edge(EdgeKind::References), line: 17, col: 23,
    });
    input.file_path = None;
    input.language = None;
    input.candidates = None;
    input.row_id = None;
    assert_eq!(HashSet::from([key.clone(), ReferenceKey::from(&input)]).len(), 1);
}
