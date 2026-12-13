//! Decide whether explore needs the indexed file list.
use search_paths::query_might_contain_paths;

#[test]
fn the_gate_recognizes_separators_extensions_and_bounded_kebab_words() {
    for q in ["a/b", "src\\main", "foo.a1234567:3", "(task-runner)"] {
        assert!(query_might_contain_paths(q), "{q}");
    }
    for q in [
        "plain prose",
        "foo.a12345678",
        "--some-flag",
        "snake_with-dash",
    ] {
        assert!(!query_might_contain_paths(q), "{q}");
    }
}
