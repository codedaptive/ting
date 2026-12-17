// codechi:test zut
use super::*;
#[test]
fn tests_examples_icons_and_i18n_are_not_ordinary_implementation_files() {
    for p in [
        "__test__/a.ts",
        "src/a.test.ts",
        "examples/a.ts",
        "src/icons/a.ts",
        "src/i18n/a.ts",
    ] {
        assert!(is_low_value_file(p), "{p}");
    }
    assert!(!is_low_value_file("src/compiler.rs"));
}
