// codechi:test zut
use super::is_pascal_built_in;

#[test]
fn zut_is_pascal_built_in() {
    let rows = [
        ("Create", true),
        ("create", true),
        ("TObject", true),
        ("System.SysUtils.Format", true),
        ("system.TypeInfo", true),
        ("Vcl.Forms", true),
        ("IdHTTPGet", true),
        ("TDefaultRSAProvider.Create", false),
        ("BuildJWT", false),
        ("Formats", false),
    ];
    for (name, expected) in rows {
        assert_eq!(is_pascal_built_in(name), expected, "{name}");
    }
}
