// codechi:test zut
//! Singular test folders are slash-delimited, ASCII-case insensitive, and separate from a file basename.
use super::is_low_value_file::is_low_value_file;
use std::collections::BTreeSet;
#[test]
fn dominant_low_value_uses_shared_wide_filter_and_exact_singular_folders() {
    let generated = BTreeSet::from(["src/plain.ts".into()]);
    for path in [
        "__test__/x.ts",
        "src/__TEST__/x.ts",
        "examples/x.ts",
        "src/plain.ts",
        "api/rpc.pb.go",
    ] {
        assert!(is_low_value_file(path, &generated), "{path}");
    }
    for path in [
        "src/core.ts",
        "src/__test__",
        "src/my__test__/x.ts",
        "src/com/samples/Core.ts",
    ] {
        assert!(!is_low_value_file(path, &generated), "{path}");
    }
}
