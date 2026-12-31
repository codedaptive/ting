// codechi:test rit
use super::pascal_fixture::project;
use super::{pascal_includes_of, PascalMemo};

const UNIT: &str = "unit Unit1;
{$I defs.inc}
{$INCLUDE 'sub\\more'}
{$IFDEF X}{$I defs.inc}{$ENDIF}
{$I missing.inc}
{$I+}
";

#[test]
fn zut_pascal_includes_of() {
    let ctx = project(
        &[
            ("src/unit1.pas", UNIT),
            ("src/defs.inc", ""),
            ("other/defs.inc", ""),
            ("src/more.inc", ""),
            ("src/notes.txt", "{$I defs.inc}"),
            ("src/self.inc", "{$I self.inc}"),
        ],
        vec![],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>); 3] = [
        ("src/unit1.pas", vec!["src/defs.inc", "src/more.inc"]),
        ("src/notes.txt", vec![]),
        ("src/self.inc", vec![]),
    ];
    for (path, expected) in rows {
        assert_eq!(&*pascal_includes_of(path, &ctx, &memo), expected, "{path}");
    }
}
