// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{is_procedural_data, PascalMemo};
use ::shared::NodeKind;

const FIELDS: &str = "  FOnChange: TNotifyEvent;
  FCount: Integer;
  FProc: procedure of object;
  FList: TStringList;
";

#[test]
fn zut_is_procedural_data() {
    let ctx = project(&[("u.pas", FIELDS)], vec![]);
    let memo = PascalMemo::default();
    let rows = [("FOnChange", 1, true), ("FCount", 2, false), ("FProc", 3, true), ("FList", 4, false)];
    for (name, line, expected) in rows {
        let field = pnode(name, NodeKind::Field, name, name, "u.pas", line);
        assert_eq!(is_procedural_data(&field, &ctx, &memo), expected, "{name}");
    }
}
