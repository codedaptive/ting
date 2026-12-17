// codechi:test rit
//! A Pascal receiver's declaration in the routine around the call. Expected values from fork name-matcher.ts:
//! 22914-22918, :23375-23451 and :23596-23631.

use super::pascal_local_receiver_reading::pascal_local_receiver_reading;
use ::resolve_base::test_support::{context_of, node, uref};
use ::shared::{EdgeKind, Language, Node, NodeKind};

const UNIT: &str = "unit U;
implementation
procedure TFoo.Outer;
var
  L: TFirst;
  LA, LB: TKeySet;
  P: PFoo;
  procedure Inner;
  var L: TOther;
  begin
  end;
begin
  L.Go; LA.Go; P.Go; M.Go;
end;
procedure TFoo.Second;
var M := TMade.Create;
begin
  M.Go; L.Go;
end;
";

const GLOBALS: &str = "var
  GA, GB: TGlobal;
  G: TSingle;
procedure Run;
begin
  GA.Go; G.Go;
end;
";

/// A Pascal node of `kind` spanning lines `start..=end` of `u.pas`.
fn spanning(kind: NodeKind, qualified_name: &str, start: u32, end: u32) -> Node {
    Node { end_line: end, ..node(qualified_name, kind, qualified_name, qualified_name, "u.pas", Language::Pascal, start) }
}

#[test]
fn zut_pascal_local_receiver_reading() {
    let mut ctx = context_of(vec![
        spanning(NodeKind::Method, "TFoo.Outer", 3, 14),
        spanning(NodeKind::Function, "TFoo.Outer::Inner", 8, 11),
        spanning(NodeKind::Method, "TFoo.Second", 15, 19),
        node("PFoo", NodeKind::TypeAlias, "PFoo", "PFoo", "t.pas", Language::Pascal, 2),
    ]);
    ctx.add_file("u.pas", UNIT);
    ctx.add_file("v.pas", GLOBALS);
    ctx.add_file("t.pas", "type\n  PFoo = ^TFoo;\n");
    let read = |receiver, file, line| {
        let r = uref("c", "Go", EdgeKind::Calls.into(), file, Language::Pascal, line);
        pascal_local_receiver_reading(receiver, &r, &ctx)
    };
    let rows = [
        ("past a nested routine's own local", read("L", "u.pas", 13), Some(("TFirst", 5, "TFirst"))),
        ("a name list in the routine's own lines", read("LA", "u.pas", 13), Some(("TKeySet", 6, "TKeySet"))),
        ("a pointer type read through", read("P", "u.pas", 13), Some(("TFoo", 7, "PFoo"))),
        ("a later routine's local", read("M", "u.pas", 13), None),
        ("a constructed inline var", read("M", "u.pas", 18), Some(("TMade", 16, "TMade"))),
        ("an earlier routine's local", read("L", "u.pas", 18), None),
        ("inside the nested routine", read("L", "u.pas", 10), Some(("TOther", 9, "TOther"))),
        ("a single global above the header", read("G", "v.pas", 6), Some(("TSingle", 3, "TSingle"))),
        ("a name list above the header", read("GA", "v.pas", 6), None),
    ];
    for (label, got, want) in rows {
        let got = got.as_ref().map(|(name, line, raw)| (name.as_str(), *line, raw.as_str()));
        assert_eq!(got, want, "{label}");
    }
}
