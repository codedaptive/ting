// codechi:test rit
use super::pascal_fixture::project;
use super::{unit_files_of, PascalMemo};

#[test]
fn zut_unit_files_of() {
    let ctx = project(
        &[
            ("src/main.pas", "unit Main;\n{$I a.inc}\n"),
            ("src/a.inc", "{$I b.inc}\n"),
            ("src/b.inc", ""),
            ("src/lone.pas", "unit Lone;\n"),
            ("other/x.inc", ""),
        ],
        vec![],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>); 4] = [
        ("src/main.pas", vec!["src/main.pas", "src/a.inc", "src/b.inc"]),
        ("src/b.inc", vec!["src/main.pas", "src/a.inc", "src/b.inc"]),
        ("src/lone.pas", vec!["src/lone.pas"]),
        ("other/x.inc", vec!["other/x.inc"]),
    ];
    for (path, expected) in rows {
        assert_eq!(&*unit_files_of(path, &ctx, &memo), expected, "{path}");
    }
}
