// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::declared_under_condition;
use ::shared::{Node, NodeKind};

const UNIT: &str = "{$IFDEF DEBUG}
procedure A;
{$ENDIF}
procedure B;
{$IF CompilerVersion > 20}
procedure C;
{$IFEND}
procedure D;
{$IFDEF X}{$IFNDEF Y}
{$ENDIF}
procedure E;
{$ENDIF}
{$IFOPT R+} procedure F; {$ENDIF} procedure G;
{$ifdef debug}
procedure H;
{$endif}
";

#[test]
fn zut_declared_under_condition() {
    let ctx = project(&[("u.pas", UNIT)], vec![]);
    let rows = [
        ("inside {$IFDEF}", "A", 2, 0, true),
        ("after {$ENDIF}", "B", 4, 0, false),
        ("inside {$IF}", "C", 6, 0, true),
        ("after {$IFEND}", "D", 8, 0, false),
        ("one of two nested blocks closed", "E", 11, 0, true),
        ("after {$IFOPT} on its own line", "F", 13, 12, true),
        ("after {$ENDIF} on its own line", "G", 13, 34, false),
        ("inside lowercase {$ifdef}", "H", 15, 0, true),
    ];
    for (label, name, line, column, expected) in rows {
        let node = Node { start_column: column, ..pnode(name, NodeKind::Function, name, name, "u.pas", line) };
        assert_eq!(declared_under_condition(&node, &ctx), expected, "{label}");
    }
}
