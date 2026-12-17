// codechi:test rit
use super::pascal_fixture::pnode;
use super::routine_result_type;
use ::shared::{Node, NodeKind};

#[test]
fn zut_routine_result_type() {
    let rows = [
        (Some("TFoo"), Some("(A: Integer): TBar;"), Some("TFoo")),
        (Some(""), Some("(A: Integer): TBar;"), None),
        (None, Some("(A: Integer): TBar;"), Some("TBar")),
        (None, Some("(A: Integer): Sys.TBar"), Some("Sys.TBar")),
        (None, Some("(A: Integer)"), None),
        (None, None, None),
    ];
    for (return_type, signature, expected) in rows {
        let routine = Node {
            return_type: return_type.map(str::to_string),
            signature: signature.map(str::to_string),
            ..pnode("f", NodeKind::Function, "F", "F", "u.pas", 1)
        };
        assert_eq!(routine_result_type(&routine).as_deref(), expected, "{return_type:?} {signature:?}");
    }
}
