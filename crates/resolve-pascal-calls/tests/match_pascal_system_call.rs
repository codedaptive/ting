use ::resolve_base_model::types::ResolvedBy;
use ::shared_model::{EdgeKind, Language, NodeKind};
use resolve_context_memory::context_of;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_pascal_calls::pascal_built_in_answer;
use resolve_pascal_outline::PascalMemo;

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
    let mut ctx = context_of(vec![
        node("list", NodeKind::Class, "TKeyList", "TKeyList", "u.pas", Language::Pascal, 1),
        node("length", NodeKind::Field, "Length", "TKeyList::Length", "u.pas", Language::Pascal, 2),
        node("delete", NodeKind::Method, "Delete", "TKeyList::Delete", "u.pas", Language::Pascal, 3),
        node("trim", NodeKind::Function, "Trim", "Trim", "u.pas", Language::Pascal, 6),
        node("pos", NodeKind::Function, "Pos", "Pos", "u.pas", Language::Pascal, 8),
        node("clear", NodeKind::Method, "Clear", "TKeyList::Clear", "u.pas", Language::Pascal, 9),
    ]);
    ctx.add_file("u.pas", UNIT);
    let rows = [
        ("method the class declares", "Delete", 11, Some(("delete", ResolvedBy::InstanceMethod, 0.9))),
        ("field that holds no routine", "Length", 12, None),
        ("nothing in scope", "Format", 13, None),
        ("unit function under {$IFNDEF UNICODE}", "Trim", 14, None),
        ("unit function after {$ENDIF}", "Pos", 15, Some(("pos", ResolvedBy::ExactMatch, 0.9))),
    ];
    for (label, name, line, expected) in rows {
        let mut r = uref("clear", name, EdgeKind::Calls.into(), "u.pas", Language::Pascal, line);
        r.column = 2;
        let found = pascal_built_in_answer(&r, &ctx, &PascalMemo::default()).expect("System owns the call");
        let found = found.map(|f| (f.target_node_id, f.resolved_by, f.confidence));
        assert_eq!(found, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{label}");
    }
}
