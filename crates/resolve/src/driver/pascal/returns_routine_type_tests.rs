// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{returns_routine_type, PascalMemo};
use ::shared::{Node, NodeKind};

#[test]
fn zut_returns_routine_type() {
    let ctx = project(&[], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        (NodeKind::Function, Some("TNotifyEvent"), None, true),
        (NodeKind::Method, Some("Integer"), None, false),
        (NodeKind::Method, None, Some(": TProc;"), true),
        (NodeKind::Function, None, Some("(A: Integer)"), false),
        (NodeKind::Field, Some("TNotifyEvent"), None, false),
    ];
    for (kind, return_type, signature, expected) in rows {
        let routine = Node {
            return_type: return_type.map(str::to_string),
            signature: signature.map(str::to_string),
            ..pnode("f", kind, "F", "F", "u.pas", 1)
        };
        assert_eq!(returns_routine_type(&routine, &ctx, &memo), expected, "{kind:?} {return_type:?} {signature:?}");
    }
}
