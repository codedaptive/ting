// codechi:test rit
use std::rc::Rc;

use super::pascal_fixture::{pnode, project};
use super::{pascal_supertypes, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_pascal_supertypes_memoized() {
    let ctx = project(&[("u.pas", "  TChild = class(TBase, IFoo)\n  end;\n")], vec![]);
    let memo = PascalMemo::default();
    let cls = pnode("child", NodeKind::Class, "TChild", "TChild", "u.pas", 1);
    let first = pascal_supertypes(&cls, &ctx, &memo);
    assert_eq!(&*first, ["TBase", "IFoo"]);
    assert!(Rc::ptr_eq(&first, &pascal_supertypes(&cls, &ctx, &memo)));
}
