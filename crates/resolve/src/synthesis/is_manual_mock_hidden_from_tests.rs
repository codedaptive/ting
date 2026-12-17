// codechi:test zut
//! Production-only mock hiding (fork 4fdda779, name-matcher.ts:2255-2257).

use super::is_manual_mock_hidden_from;

#[test]
fn production_cannot_resolve_a_mock_but_test_code_can() {
    assert!(is_manual_mock_hidden_from("__mocks__/api.ts", "src/app.ts"));
    assert!(!is_manual_mock_hidden_from(
        "__mocks__/api.ts",
        "src/app.test.ts"
    ));
    assert!(!is_manual_mock_hidden_from(
        "__mocks__/api.ts",
        "tests/app.ts"
    ));
    assert!(!is_manual_mock_hidden_from(
        "__mocks__/api.ts",
        "__mocks__/other.ts"
    ));
}

#[test]
fn ordinary_candidates_remain_visible_from_every_source() {
    assert!(!is_manual_mock_hidden_from("src/api.ts", "src/app.ts"));
    assert!(!is_manual_mock_hidden_from("src/api.ts", "tests/app.ts"));
}
