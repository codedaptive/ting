// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{unit_declaration, PascalMemo};
use ::shared::{Node, NodeKind};

fn signed(signature: &str, n: Node) -> Node {
    Node { signature: Some(signature.into()), ..n }
}

#[test]
fn zut_unit_declaration() {
    let ctx = project(
        &[("u.pas", "")],
        vec![
            signed("(A: Integer)", pnode("run_args", NodeKind::Function, "Run", "Run", "u.pas", 2)),
            signed("", pnode("run_bare", NodeKind::Function, "Run", "Run", "u.pas", 20)),
            Node { start_column: 4, ..pnode("lost", NodeKind::Function, "Lost", "Lost", "u.pas", 5) },
            pnode("count_fn", NodeKind::Function, "Count", "Count", "u.pas", 6),
            pnode("count_var", NodeKind::Variable, "Count", "Count", "u.pas", 7),
            pnode("red", NodeKind::EnumMember, "Red", "TColor::Red", "u.pas", 8),
            pnode("go", NodeKind::Method, "Go", "TFoo::Go", "u.pas", 9),
            pnode("fx", NodeKind::Variable, "FX", "TFoo::FX", "u.pas", 10),
            pnode("far", NodeKind::Function, "Far", "Far", "other.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("run", "u.pas", Some("run_bare")),
        ("lost", "other.pas", None),
        ("lost", "u.pas", Some("lost")),
        ("count", "u.pas", Some("count_var")),
        ("red", "u.pas", Some("red")),
        ("go", "u.pas", None),
        ("fx", "u.pas", None),
        ("far", "u.pas", None),
    ];
    for (lower, from, expected) in rows {
        let found = unit_declaration("u.pas", lower, from, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{lower} from {from}");
    }
}
