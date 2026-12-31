// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{match_pascal_system_call, PascalMemo};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, NodeKind};

const UNIT: &str = "type TKeyList = class
  Length: Integer;
  procedure Delete(Index: Integer);
end;
{$IFNDEF UNICODE}
function Trim(S: string): string;
{$ENDIF}
function Pos(S: string): Integer;
procedure TKeyList.Clear;
begin
  Delete(0);
  Length(1);
  Format('a');
  Trim('a');
  Pos('a');
end;
";

#[test]
fn zut_match_pascal_system_call() {
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            pnode("list", NodeKind::Class, "TKeyList", "TKeyList", "u.pas", 1),
            pnode("length", NodeKind::Field, "Length", "TKeyList::Length", "u.pas", 2),
            pnode("delete", NodeKind::Method, "Delete", "TKeyList::Delete", "u.pas", 3),
            pnode("trim", NodeKind::Function, "Trim", "Trim", "u.pas", 6),
            pnode("pos", NodeKind::Function, "Pos", "Pos", "u.pas", 8),
            pnode("clear", NodeKind::Method, "Clear", "TKeyList::Clear", "u.pas", 9),
        ],
    );
    let rows = [
        ("method the class declares", "Delete", 11, Some(("delete", ResolvedBy::InstanceMethod, 0.9))),
        ("field that holds no routine", "Length", 12, None),
        ("nothing in scope", "Format", 13, None),
        ("unit function under {$IFNDEF UNICODE}", "Trim", 14, None),
        ("unit function after {$ENDIF}", "Pos", 15, Some(("pos", ResolvedBy::ExactMatch, 0.9))),
    ];
    for (label, name, line, expected) in rows {
        let r = UnresolvedRef {
            reference_name: name.into(),
            reference_kind: EdgeKind::Calls.into(),
            column: 2,
            ..pref("clear", "u.pas", line)
        };
        let found = match_pascal_system_call(&r, &ctx, &PascalMemo::default());
        let found = found.map(|f| (f.target_node_id, f.resolved_by, f.confidence));
        assert_eq!(found, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{label}");
    }
}
