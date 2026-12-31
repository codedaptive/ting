// codechi:test rit
use super::test_support::*;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
fn references_use_the_current_scope_and_leave_transport_fields_absent() {
    with_context("fn f() {}", &Config::default(), |ctx, root| {
        ctx.add_ref(
            "target".into(),
            EdgeKind::References,
            root.named_child(0).unwrap(),
        );
        let reference = &ctx.result.unresolved_references[0];
        assert_eq!(reference.from_node_id, "file:src/test.rs");
        assert_eq!(
            reference.reference_kind,
            ReferenceKind::Edge(EdgeKind::References)
        );
        assert_eq!((reference.line, reference.column), (1, 0));
        assert!(
            reference.file_path.is_none()
                && reference.language.is_none()
                && reference.candidates.is_none()
                && reference.row_id.is_none()
        );
    });
}
