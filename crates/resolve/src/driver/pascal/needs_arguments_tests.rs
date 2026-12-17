// codechi:test rit
use super::needs_arguments;
use super::pascal_fixture::pnode;
use ::shared::{Node, NodeKind};

#[test]
fn zut_needs_arguments() {
    let rows = [
        (Some("(A: Integer)"), true),
        (Some("(A: Integer = 0)"), false),
        (Some("(A: Integer = 0; B: string)"), true),
        (Some("()"), false),
        (Some("  (Sender: TObject); override;"), true),
        (Some("(const F: TFunc = nil; G: Integer = (1))"), false),
        (Some(": Integer"), false),
        (Some(""), false),
        (None, false),
    ];
    for (signature, expected) in rows {
        let routine =
            Node { signature: signature.map(str::to_string), ..pnode("f", NodeKind::Method, "F", "T::F", "u.pas", 1) };
        assert_eq!(needs_arguments(&routine), expected, "{signature:?}");
    }
}
