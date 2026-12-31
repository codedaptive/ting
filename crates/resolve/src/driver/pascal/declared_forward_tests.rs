// codechi:test rit
use super::declared_forward;
use super::pascal_fixture::{pnode, project};
use ::shared::{Node, NodeKind};

const UNIT: &str = "procedure TFoo.Bar;
  procedure Late(A: Integer;
    B: Integer); forward;
  procedure Early;
  begin
    Late(1, 2);
  end;
  procedure Late(A: Integer; B: Integer);
  begin
  end;
begin
end;
";

fn nested(name: &str, line: u32) -> Node {
    Node { start_column: 2, ..pnode(name, NodeKind::Function, name, &format!("TFoo::Bar::{name}"), "u.pas", line) }
}

#[test]
fn zut_declared_forward() {
    let ctx = project(&[("u.pas", UNIT)], vec![]);
    let rows = [("Late", 8, 6, true), ("Late", 8, 2, true), ("Late", 8, 1, false), ("Early", 4, 6, false)];
    for (name, start, line, expected) in rows {
        assert_eq!(declared_forward(&nested(name, start), line, &ctx), expected, "{name} at {line}");
    }
}
