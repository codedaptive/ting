// codechi:test zut
use crate::paths::node_is_absolute;

#[test]
fn zut_node_is_absolute() {
    let cases = [
        ("/usr/include", false, true),
        ("/usr/include", true, true),
        ("\\x", false, false),
        ("\\x", true, true),
        ("C:\\x", false, false),
        ("C:\\x", true, true),
        ("c:/x", true, true),
        ("C:x", true, false),
        ("C:", true, false),
        ("x", false, false),
        ("x", true, false),
        ("", false, false),
        ("", true, false),
        ("1:\\x", true, false),
        ("./a", true, false),
    ];
    let mut failures = Vec::new();
    for (text, win32, expected) in cases {
        let actual = node_is_absolute(text, win32);
        if actual != expected {
            failures.push(format!("text={text:?}, win32={win32}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
