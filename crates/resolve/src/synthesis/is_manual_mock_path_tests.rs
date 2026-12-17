// codechi:test zut
//! Manual-mock directory matching (fork 4fdda779, name-matcher.ts:2244-2246).

use super::is_manual_mock_path;

#[test]
fn a_complete_mock_directory_matches_with_either_separator_and_case() {
    for path in [
        "src/__mocks__/api.ts",
        "__mocks__/api.ts",
        "src\\__MOCKS__\\Api.ts",
        "/__mocks__/api.ts",
        "__mocks__/",
    ] {
        assert!(is_manual_mock_path(path), "{path}");
    }
}

#[test]
fn similar_names_and_a_mock_directory_without_a_slash_do_not_match() {
    for path in [
        "src/mocks/api.ts",
        "src/__mocks__",
        "src/not__mocks__/api.ts",
        "src/__mocks__suffix/api.ts",
        "",
    ] {
        assert!(!is_manual_mock_path(path), "{path}");
    }
}
