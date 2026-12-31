// codechi:test zit
use super::owner_of;
use super::pascal_fixture::pnode;
use ::shared::NodeKind;

#[test]
fn zut_owner_of() {
    let rows = [("TFoo::Bar", "tfoo"), ("TOuter::TInner::Run", "touter::tinner"), ("Helper", "")];
    for (qn, expected) in rows {
        assert_eq!(owner_of(&pnode("n", NodeKind::Method, "N", qn, "a.pas", 1)), expected, "{qn}");
    }
}
