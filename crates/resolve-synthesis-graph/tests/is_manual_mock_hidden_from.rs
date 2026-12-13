//! Production-only mock hiding (fork 4fdda779, name-matcher.ts:2255-2257).

use resolve_synthesis_graph::is_manual_mock_hidden_from;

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
