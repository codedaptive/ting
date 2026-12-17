// codechi:test rit
use super::pascal_fixture::{ids, pnode, project};
use super::{pascal_named, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_pascal_named() {
    let ctx = project(
        &[("a.pas", ""), ("b.pas", "")],
        vec![
            pnode("foo_a", NodeKind::Class, "TFoo", "TFoo", "a.pas", 1),
            pnode("foo_b", NodeKind::Function, "TFOO", "TFOO", "b.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>); 3] = [("tfoo", vec!["foo_a", "foo_b"]), ("bar", vec![]), ("TFoo", vec![])];
    for (lower, expected) in rows {
        assert_eq!(ids(pascal_named(lower, &ctx, &memo)), expected, "{lower}");
    }
}
