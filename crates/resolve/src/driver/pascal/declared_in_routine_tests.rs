// codechi:test rit
use super::pascal_fixture::{pref, project};
use super::{declared_in_routine, PascalMemo};

const UNIT: &str = "var Outside: Integer;
procedure TFoo.Hash(Item: Pointer;
  Hasher: THasher);
var
  Count, Total: Integer;
  procedure Inner;
begin
  Hasher(0, Item, 4);
  X := Hasher; // Other: T
  Total := Outside;
end;
";

#[test]
fn zut_declared_in_routine() {
    let ctx = project(&[("u.pas", UNIT)], vec![]);
    let memo = PascalMemo::default();
    let rows = [
        ("hasher", 8, true),
        ("item", 8, true),
        ("count", 8, true),
        ("total", 10, true),
        ("inner", 8, true),
        ("other", 9, false),
        ("x", 9, false),
        ("outside", 10, false),
        ("hash", 8, false),
    ];
    for (lower, line, expected) in rows {
        assert_eq!(declared_in_routine(lower, &pref("caller", "u.pas", line), &ctx, &memo), expected, "{lower}");
    }
}
