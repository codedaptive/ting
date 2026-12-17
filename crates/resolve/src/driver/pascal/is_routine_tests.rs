// codechi:test zit
use super::is_routine;
use super::pascal_fixture::pnode;
use ::shared::NodeKind;

#[test]
fn zut_is_routine() {
    let rows = [(NodeKind::Method, true), (NodeKind::Function, true), (NodeKind::Field, false), (NodeKind::Class, false)];
    for (kind, expected) in rows {
        assert_eq!(is_routine(&pnode("n", kind, "N", "N", "a.pas", 1)), expected, "{kind:?}");
    }
}
