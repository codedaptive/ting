// codechi:test rit
use super::pascal_fixture::project;
use super::{own_unit_files, PascalMemo};

#[test]
fn zut_own_unit_files() {
    let ctx = project(
        &[("src/main.pas", "{$I a.inc}\n"), ("src/a.inc", "{$I b.inc}\n"), ("src/b.inc", "")],
        vec![],
    );
    let memo = PascalMemo::default();
    let rows: [(&str, Vec<&str>); 2] = [
        ("src/main.pas", vec!["src/main.pas", "src/a.inc", "src/b.inc"]),
        ("src/b.inc", vec!["src/b.inc", "src/main.pas", "src/a.inc"]),
    ];
    for (path, expected) in rows {
        assert_eq!(&*own_unit_files(path, &ctx, &memo), expected, "{path}");
    }
}
