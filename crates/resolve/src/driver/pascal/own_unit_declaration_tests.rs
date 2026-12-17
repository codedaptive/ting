// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{own_unit_declaration, PascalMemo};
use ::shared::NodeKind;

#[test]
fn zut_own_unit_declaration() {
    let ctx = project(
        &[("src/main.pas", "{$I vars.inc}\n"), ("src/vars.inc", ""), ("src/far.pas", "")],
        vec![
            pnode("shared", NodeKind::Variable, "Shared", "Shared", "src/vars.inc", 1),
            pnode("local", NodeKind::Function, "Local", "Local", "src/main.pas", 3),
            pnode("far", NodeKind::Function, "Far", "Far", "src/far.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("src/vars.inc", "local", Some("local")),
        ("src/main.pas", "shared", Some("shared")),
        ("src/main.pas", "far", None),
        ("src/main.pas", "absent", None),
    ];
    for (from, lower, expected) in rows {
        let found = own_unit_declaration(from, lower, &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{lower} from {from}");
    }
}
