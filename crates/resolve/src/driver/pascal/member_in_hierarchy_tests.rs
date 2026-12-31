// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{member_in_hierarchy, PascalMemo};
use ::shared::{Node, NodeKind};

const TYPES: &str = "  TBase = class
  end;
  TChild = class(TBase)
  end;
";

fn signed(signature: &str, n: Node) -> Node {
    Node { signature: Some(signature.into()), ..n }
}

#[test]
fn zut_member_in_hierarchy() {
    let base = pnode("base", NodeKind::Class, "TBase", "TBase", "u.pas", 1);
    let child = pnode("child", NodeKind::Class, "TChild", "TChild", "u.pas", 3);
    let ctx = project(
        &[("u.pas", TYPES), ("other.pas", "")],
        vec![
            base.clone(),
            child.clone(),
            signed("(A: Integer)", pnode("run_args", NodeKind::Method, "Run", "TBase::Run", "u.pas", 5)),
            signed("()", pnode("run_bare", NodeKind::Method, "Run", "TBase::Run", "u.pas", 6)),
            pnode("base_value", NodeKind::Field, "Value", "TBase::Value", "u.pas", 7),
            pnode("child_value", NodeKind::Property, "VALUE", "TChild::Value", "u.pas", 8),
            pnode("far", NodeKind::Method, "Far", "TBase::Far", "other.pas", 1),
            pnode("nested", NodeKind::Function, "Helper", "TBase::Helper", "u.pas", 9),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        (&child, "run", Some("run_bare")),
        (&child, "value", Some("child_value")),
        (&base, "value", Some("base_value")),
        (&child, "far", None),
        (&child, "helper", None),
        (&child, "nothing", None),
    ];
    for (cls, lower, expected) in rows {
        let found = member_in_hierarchy(cls, lower, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{} {lower}", cls.id);
    }
}
