// codechi:test zut
use std::path::Path;

use super::is_within_dir::is_within_dir;

#[test]
fn zut_is_within_dir() {
    let cases = [
        ("/r", "/r", false, true),
        ("/r/x", "/r", false, true),
        ("/r2/x", "/r", false, false),
        ("/etc", "/r", false, false),
        ("/R/x", "/r", false, false),
        ("/R/x", "/r", true, true),
        ("/r/x", "/R", true, true),
        ("/R2/x", "/r", true, false),
        ("/", "/", false, true),
        ("/a", "/", false, true),
    ];
    let mut failures = Vec::new();
    for (child, parent, fold_case, expected) in cases {
        let actual = is_within_dir(Path::new(child), Path::new(parent), fold_case);
        if actual != expected {
            failures.push(format!(
                "child={child:?}, parent={parent:?}, fold_case={fold_case}: expected {expected}, got {actual}"
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
