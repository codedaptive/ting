// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{type_of_member, PascalMemo};
use ::shared::{Node, NodeKind};

const UNIT: &str = "  TFoo = class
  TBar = class
    FFoo: TFoo;
    FCount: Integer;
    property Owner: Units.TFoo read FOwner;
";

#[test]
fn zut_type_of_member() {
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "u.pas", 1),
            pnode("bar", NodeKind::Class, "TBar", "TBar", "u.pas", 2),
        ],
    );
    let memo = PascalMemo::default();
    let get_foo = Node {
        signature: Some("(A: Integer): TFoo".into()),
        ..pnode("get_foo", NodeKind::Method, "GetFoo", "TBar::GetFoo", "u.pas", 9)
    };
    let get_none = Node {
        signature: Some("(A: Integer)".into()),
        ..pnode("get_none", NodeKind::Method, "Run", "TBar::Run", "u.pas", 10)
    };
    let rows = [
        (pnode("ffoo", NodeKind::Field, "FFoo", "TBar::FFoo", "u.pas", 3), Some("foo")),
        (pnode("fcount", NodeKind::Field, "FCount", "TBar::FCount", "u.pas", 4), None),
        (pnode("owner", NodeKind::Property, "Owner", "TBar::Owner", "u.pas", 5), Some("foo")),
        (get_foo, Some("foo")),
        (get_none, None),
    ];
    for (member, expected) in rows {
        let found = type_of_member(&member, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{}", member.id);
    }
}
