// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{gate_pascal_call, PascalMemo};
use ::resolve_base::test_support::uref;
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

const UNIT: &str = "unit U;
interface
type
  TAlg = (SHA256, SHA384);
  TFoo = class
    FOnRun: TNotifyEvent;
    FCount: Integer;
    procedure Go;
  end;
var
  Hook: TNotifyEvent;
implementation
procedure TFoo.Go;
var Cb: TNotifyEvent;
  procedure Inner;
  begin
  end;
begin
  SHA256(1);
  FOnRun(Self);
  Inner;
  Hook(Self);
  X.FCount(1);
  X.FOnRun(Self);
  Ghost(Self);
  Spook(Self);
  Cb(Self);
  X.Inner;
  Go;
end;
end.
";

const OTHER: &str = "  Hook: TNotifyEvent;
  Ghost: TNotifyEvent;
  Spook: TNotifyEvent;
";

#[test]
fn zut_gate_pascal_call() {
    let ctx = project(
        &[("u.pas", UNIT), ("other.pas", OTHER), ("third.pas", "function Spook: Integer;\n")],
        vec![
            pnode("sha256", NodeKind::EnumMember, "SHA256", "TAlg::SHA256", "u.pas", 4),
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "u.pas", 5),
            pnode("on_run", NodeKind::Field, "FOnRun", "TFoo::FOnRun", "u.pas", 6),
            pnode("count", NodeKind::Field, "FCount", "TFoo::FCount", "u.pas", 7),
            pnode("go", NodeKind::Method, "Go", "TFoo::Go", "u.pas", 8),
            pnode("hook", NodeKind::Variable, "Hook", "Hook", "u.pas", 11),
            pnode("inner", NodeKind::Function, "Inner", "TFoo::Go::Inner", "u.pas", 15),
            pnode("other_hook", NodeKind::Variable, "Hook", "Hook", "other.pas", 1),
            pnode("ghost", NodeKind::Variable, "Ghost", "Ghost", "other.pas", 2),
            pnode("spook", NodeKind::Variable, "Spook", "Spook", "other.pas", 3),
            pnode("spook_fn", NodeKind::Function, "Spook", "Spook", "third.pas", 1),
        ],
    );
    let memo = PascalMemo::default();
    let calls = ReferenceKind::Edge(EdgeKind::Calls);
    let references = ReferenceKind::Edge(EdgeKind::References);
    let rows = [
        (calls, "SHA256", 19, Some("sha256"), None),
        (references, "SHA256", 19, Some("sha256"), Some(("sha256", ResolvedBy::Fuzzy, 0.5))),
        (calls, "FOnRun", 20, Some("on_run"), Some(("on_run", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Inner", 21, Some("inner"), Some(("inner", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Inner", 28, Some("inner"), None),
        (calls, "Hook", 22, Some("hook"), Some(("hook", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Hook", 22, Some("other_hook"), Some(("hook", ResolvedBy::ExactMatch, 0.9))),
        (calls, "FCount", 23, Some("count"), None),
        (calls, "FOnRun", 24, Some("on_run"), Some(("on_run", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Ghost", 25, Some("ghost"), Some(("ghost", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Spook", 26, Some("spook"), None),
        (calls, "Cb", 27, Some("ghost"), None),
        (calls, "Go", 29, Some("go"), Some(("go", ResolvedBy::Fuzzy, 0.5))),
        (calls, "Go", 29, None, None),
    ];
    for (kind, name, line, target, expected) in rows {
        let r = uref("go", name, kind, "u.pas", Language::Pascal, line);
        let r = UnresolvedRef { column: 2, ..r };
        let found = target.map(|id| ResolvedRef::new(&r, id, 0.5, ResolvedBy::Fuzzy));
        let gated = gate_pascal_call(found, &r, &ctx, &memo).map(|g| (g.target_node_id, g.resolved_by, g.confidence));
        assert_eq!(gated, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{kind:?} {name} {line} {target:?}");
    }
}
