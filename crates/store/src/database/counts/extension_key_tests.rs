// codechi:test zut
use super::extension_key::extension_key;

#[test]
fn extension_key_counts_by_extension_cases() {
    let cases = [
        ("src/A.RS", Some("rs")), ("b.rs", Some("rs")), (".foo.Rs", Some("rs")),
        ("archive.tar.gz", Some("gz")), (".env", None), ("dir.d/.env", None),
        ("Makefile", None), ("dir.d/Makefile", None), ("foo.", None),
    ];
    let mut failures = Vec::new();
    for (path, expected) in cases {
        let actual = extension_key(path);
        if actual.as_deref() != expected { failures.push((path, expected, actual)); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
