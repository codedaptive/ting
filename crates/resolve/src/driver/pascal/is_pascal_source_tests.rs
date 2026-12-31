// codechi:test zut
use super::is_pascal_source;

#[test]
fn zut_is_pascal_source() {
    let rows = [
        ("src/a.pas", true),
        ("src/B.PAS", true),
        ("x.dpr", true),
        ("x.dpk", true),
        ("x.lpr", true),
        ("x.inc", true),
        ("x.dfm", false),
        ("x.pasx", false),
    ];
    for (path, expected) in rows {
        assert_eq!(is_pascal_source(path), expected, "{path}");
    }
}
