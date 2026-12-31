// codechi:test rit
use super::pascal_fixture::project;
use super::{pascal_headers, PascalMemo, RoutineHeader};

/// The unit `pascal_headers`, `header_class_at` and `routine_header_at` are tested on.
pub(super) const HEADED_UNIT: &str = "unit U;
interface
procedure Free;
implementation
procedure TFoo.Bar;
begin
end;
class function TList<T>.TEnum.Make(A: T): T;
function Helper: Integer;
initialization
  procedure Indented;
";

fn header(line: u32, class_qn: Option<&str>, routine: bool) -> RoutineHeader {
    RoutineHeader { line, class_qn: class_qn.map(str::to_string), routine }
}

#[test]
fn zut_pascal_headers() {
    let ctx = project(&[("u.pas", HEADED_UNIT), ("empty.pas", "")], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        (
            "u.pas",
            vec![
                header(3, None, true),
                header(5, Some("TFoo"), true),
                header(7, None, false),
                header(8, Some("TList::TEnum"), true),
                header(9, None, true),
                header(10, None, false),
            ],
        ),
        ("empty.pas", vec![]),
    ];
    for (path, expected) in rows {
        assert_eq!(&*pascal_headers(path, &ctx, &memo), expected, "{path}");
    }
}
