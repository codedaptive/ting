// codechi:test rit
use super::pascal_fixture::{pnode, project};
use super::{yields_value, PascalMemo};
use ::shared::{Node, NodeKind};

const ROUTINES: &str = "  procedure Run;
  function Make: TFoo;
  constructor Create;
  destructor Destroy;
";

#[test]
fn zut_yields_value() {
    let ctx = project(&[("u.pas", ROUTINES)], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        (1, Some("Integer"), true),
        (1, Some(""), false),
        (1, None, false),
        (2, None, true),
        (3, None, true),
        (4, None, false),
    ];
    for (line, return_type, expected) in rows {
        let routine = Node {
            return_type: return_type.map(str::to_string),
            ..pnode(&format!("r{line}{return_type:?}"), NodeKind::Method, "R", "T::R", "u.pas", line)
        };
        assert_eq!(yields_value(&routine, &ctx, &memo), expected, "line {line} {return_type:?}");
    }
}
