// codechi:test zut
use super::declared_root_dir::declared_root_dir;

#[test]
fn normalize_declared_root_dir() {
    for (label, raw, expected) in [
        ("relative", "  './src/lib///' ", Some("svc/src/lib")),
        ("quoted", "\"pkg\"", Some("svc/pkg")),
        ("empty", "''", None),
        ("dot", ".", None),
        ("parent", "./../elsewhere", None),
        ("dot prefix", "..private", None),
        ("absolute", "/lib", None),
        ("drive", r"C:\lib", None),
        ("backslash", r"\lib", None),
    ] {
        assert_eq!(declared_root_dir("svc", raw).as_deref(), expected, "{label}");
    }
}
