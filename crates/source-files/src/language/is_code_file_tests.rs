// codechi:test zut
use crate::is_code_file;

#[test]
fn classifies_code_files() {
    for (path, expected) in [
        ("src/a.rs", true), ("b.ts", true), ("c.yaml", true), ("d.yml", true),
        ("e.xml", true), ("f.properties", true), ("conf/routes", true),
        ("x.zig", true), ("y.pl", true), ("Z.PL", true),
        ("Cargo.toml", false), ("package.json", false), ("Cargo.lock", false),
        ("README.md", false), ("Makefile", false), (".env", false),
        (".bashrc", false), ("notes.txt", false), ("a.v1/Makefile", false),
    ] {
        assert_eq!(is_code_file(path), expected, "{path}");
    }
}
