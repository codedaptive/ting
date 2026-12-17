// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{pascal_built_in_answer, PascalMemo};
use ::resolve_base::types::UnresolvedRef;
use ::shared::{EdgeKind, Language, NodeKind};

const LIST: &str = "type TKeyList = class
  procedure Delete(Index: Integer);
  procedure Format(const S: string);
  procedure Clear;
end;
procedure TKeyList.Clear;
begin
  Delete(0);
  Create(1);
  Format('%d', [1]);
  X.Format('a');
  Free;
  BuildJWT;
  Abort;
end;
";

/// A `kind` reference named `name` from `from` at `line`, column 2, of `u.pas`.
fn at(kind: EdgeKind, name: &str, from: &str, line: u32) -> UnresolvedRef {
    UnresolvedRef { reference_name: name.into(), reference_kind: kind.into(), column: 2, ..pref(from, "u.pas", line) }
}

#[test]
fn zut_pascal_built_in_answer() {
    let ctx = project(
        &[("u.pas", LIST)],
        vec![
            pnode("list", NodeKind::Class, "TKeyList", "TKeyList", "u.pas", 1),
            pnode("delete", NodeKind::Method, "Delete", "TKeyList::Delete", "u.pas", 2),
            pnode("format", NodeKind::Method, "Format", "TKeyList::Format", "u.pas", 3),
            pnode("clear", NodeKind::Method, "Clear", "TKeyList::Clear", "u.pas", 6),
            pnode("inner", NodeKind::Function, "Inner", "TKeyList::Clear::Inner", "u.pas", 7),
        ],
    );
    let csharp = UnresolvedRef { language: Language::Csharp, ..at(EdgeKind::Calls, "Create", "clear", 9) };
    let rows = [
        ("C# Create call", csharp, None),
        ("project name BuildJWT", at(EdgeKind::Calls, "BuildJWT", "clear", 13), None),
        ("bare Create call", at(EdgeKind::Calls, "Create", "clear", 9), Some(None)),
        ("TObject reference", at(EdgeKind::References, "TObject", "clear", 9), Some(None)),
        ("bare Abort call, no Abort in scope", at(EdgeKind::Calls, "Abort", "clear", 14), Some(None)),
        ("bare Delete call, TKeyList declares Delete", at(EdgeKind::Calls, "Delete", "clear", 8), Some(Some("delete"))),
        ("bare Format call, TKeyList declares Format", at(EdgeKind::Calls, "Format", "clear", 10), Some(Some("format"))),
        ("X.Format call, not bare: TKeyList's Format is not it", at(EdgeKind::Calls, "Format", "clear", 11), Some(None)),
        ("bare Free call from a nested routine, no Free in scope", at(EdgeKind::Calls, "Free", "inner", 12), Some(None)),
    ];
    for (label, r, expected) in rows {
        let answer = pascal_built_in_answer(&r, &ctx, &PascalMemo::default());
        let target = answer.as_ref().map(|found| found.as_ref().map(|f| f.target_node_id.as_str()));
        assert_eq!(target, expected, "{label}");
    }
}
