// codechi:test rit
use super::bare_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn carries_no_file_language_or_candidates() {
    let r = bare_ref("file:1", "snippets/card.liquid".into(), EdgeKind::References, 3, 2);
    assert_eq!((r.from_node_id.as_str(), r.reference_name.as_str()), ("file:1", "snippets/card.liquid"));
    assert_eq!(r.reference_kind, ReferenceKind::Edge(EdgeKind::References));
    assert_eq!((r.line, r.column), (3, 2));
    assert_eq!((r.file_path, r.language, r.candidates, r.row_id), (None, None, None, None));
}
