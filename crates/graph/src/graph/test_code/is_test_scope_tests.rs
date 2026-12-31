// codechi:test zut
use super::is_test_scope;

#[test]
fn zut_recognises_a_test_scope_inside_a_file() {
    assert!(is_test_scope("tests::row_sizes_match"));
    assert!(is_test_scope("Fixtures.Tests.Helper"));
    assert!(!is_test_scope("Latest.value"));
}

#[test]
fn zut_recognises_each_test_segment_case_insensitively() {
    for name in ["TEST", "Tests", "__TESTS__", "Spec", "SPECS", "Testing"] {
        assert!(is_test_scope(name), "{name}");
    }
}

#[test]
fn zut_splits_on_runs_of_all_scope_separators() {
    for name in [
        "pkg.test.item",
        "pkg::test::item",
        "pkg/test/item",
        "pkg\\test\\item",
        "pkg#test#item",
        "pkg>test>item",
        "pkg.:/\\#>test.:/\\#>item",
    ] {
        assert!(is_test_scope(name), "{name}");
    }
}

#[test]
fn zut_does_not_match_partial_or_empty_segments() {
    for name in ["", ".::/\\#>", "testing_helper", "contest", "specification"] {
        assert!(!is_test_scope(name), "{name}");
    }
}
