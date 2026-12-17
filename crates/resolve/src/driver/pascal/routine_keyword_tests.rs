// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{routine_keyword, PascalMemo};
use ::shared::NodeKind;

const ROUTINES: &str = "  procedure Run;
  class function Make: TFoo;
  constructor Create;
  property X;
  FUNCTION Up: Integer;
  destructor Destroy; override;
";

#[test]
fn zut_routine_keyword() {
    let ctx = project(&[("u.pas", ROUTINES)], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        (1, Some("procedure")),
        (2, Some("function")),
        (3, Some("constructor")),
        (4, None),
        (5, Some("function")),
        (6, Some("destructor")),
        (40, None),
    ];
    for (line, expected) in rows {
        let routine = pnode(&format!("r{line}"), NodeKind::Method, "R", "T::R", "u.pas", line);
        assert_eq!(routine_keyword(&routine, &ctx, &memo), expected, "line {line}");
    }
}
