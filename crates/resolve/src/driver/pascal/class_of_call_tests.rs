// codechi:test rit
use super::pascal_fixture::{pnode, pref, project};
use super::{class_of_call, PascalMemo};
use ::shared::NodeKind;

const UNIT: &str = "unit U;
  TFoo = class
  TBaz = class
implementation
procedure TFoo.Bar;
begin
  Run;
end;
";

#[test]
fn zut_class_of_call() {
    let ctx = project(
        &[("u.pas", UNIT)],
        vec![
            pnode("foo", NodeKind::Class, "TFoo", "TFoo", "u.pas", 2),
            pnode("baz", NodeKind::Class, "TBaz", "TBaz", "u.pas", 3),
            pnode("go", NodeKind::Method, "Go", "TBaz::Go", "u.pas", 3),
            pnode("helper", NodeKind::Function, "Helper", "Helper", "u.pas", 3),
        ],
    );
    let memo = PascalMemo::default();
    let rows = [
        ("u.pas", 7, Some("foo")),
        ("go", 3, Some("baz")),
        ("go", 8, Some("baz")),
        ("helper", 3, None),
    ];
    for (from, line, expected) in rows {
        let found = class_of_call(&pref(from, "u.pas", line), &ctx, &memo).map(|n| n.id);
        assert_eq!(found.as_deref(), expected, "{from} at {line}");
    }
}
