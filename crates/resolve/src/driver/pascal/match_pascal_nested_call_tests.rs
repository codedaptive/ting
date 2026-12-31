// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{match_pascal_nested_call, PascalMemo};
use ::resolve_base::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, NodeKind};

const UNIT: &str = "function Helper(N: Integer): Integer;
procedure Run;
  procedure Step(N: Integer);
  begin
    Helper(N);
  end;
begin
  Step(1);
  Helper(2);
end;
";

#[test]
fn zut_match_pascal_nested_call() {
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            pnode("helper", NodeKind::Function, "Helper", "Helper", "u.pas", 1),
            pnode("run", NodeKind::Function, "Run", "Run", "u.pas", 2),
            pnode("step", NodeKind::Function, "Step", "Run::Step", "u.pas", 3),
        ],
    );
    let rows = [
        ("nested routine named like the call", "run", "Step", 8, 2, Some(("step", ResolvedBy::ExactMatch, 0.95))),
        ("nested caller, unit routine in scope", "step", "Helper", 5, 4, Some(("helper", ResolvedBy::ExactMatch, 0.9))),
        ("plain caller, nothing nested", "run", "Helper", 9, 2, None),
    ];
    for (label, from, name, line, column, expected) in rows {
        let r = UnresolvedRef {
            reference_name: name.into(),
            reference_kind: EdgeKind::Calls.into(),
            column,
            ..pref(from, "u.pas", line)
        };
        let found = match_pascal_nested_call(&r, &ctx, &PascalMemo::default());
        let found = found.map(|f| (f.target_node_id, f.resolved_by, f.confidence));
        assert_eq!(found, expected.map(|(id, by, c)| (id.to_string(), by, c)), "{label}");
    }
}
