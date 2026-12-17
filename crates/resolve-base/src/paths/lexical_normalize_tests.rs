// codechi:test zut
//! Compare normalized paths as text with `\` turned to `/`, so a row fails unless `lexical_normalize` itself
//! rewrote the path (`Path` equality would collapse `.` and doubled separators on its own).

use std::path::Path;

use crate::paths::lexical_normalize;

#[test]
fn zut_lexical_normalize() {
    let cases = [
        ("/a/./b/../c", "/a/c"),
        ("/..", "/"),
        ("/a/../..", "/"),
        ("a/../../x", "../x"),
        ("../../x", "../../x"),
        ("a//b/.", "a/b"),
        ("", ""),
        ("../a/..", ".."),
        #[cfg(windows)]
        (r"C:\a\..\..\x", r"C:\x"),
    ];
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let actual = lexical_normalize(Path::new(input)).to_string_lossy().replace('\\', "/");
        let expected = expected.replace('\\', "/");
        if actual != expected {
            failures.push(format!("input={input:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
