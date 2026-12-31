// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{class_by_qualified_name, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_class_by_qualified_name() {
    let ctx = project(
        &[("u.pas", ""), ("far.pas", "")],
        vec![
            pnode("outer", NodeKind::Class, "TOuter", "TOuter", "u.pas", 1),
            pnode("inner", NodeKind::Class, "TInner", "TOuter::TInner", "u.pas", 3),
            pnode("list", NodeKind::Class, "TList<T>", "TList<T>", "u.pas", 20),
            pnode("far", NodeKind::Struct, "TFar", "TFar", "far.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("TOuter::TInner", Some("inner")),
        ("touter::tinner", Some("inner")),
        ("TList", Some("list")),
        ("TFar", Some("far")),
        ("Missing::TOuter", Some("outer")),
        ("Nope", None),
    ];
    for (qn, expected) in rows {
        let found = class_by_qualified_name(qn, "u.pas", &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{qn}");
    }
}
