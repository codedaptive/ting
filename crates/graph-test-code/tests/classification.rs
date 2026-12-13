#[path = "../../graph/tests/support/rows.rs"]
mod support;

use ::shared::{Language, NodeKind};
use graph_test_code::in_cfg_test_module;
use graph_test_code::is_test_code;
use graph_test_code::is_test_scope;
use support::node;

const SOURCE: &str = "#[cfg(test)]\nmod tests {\n    fn helper() {}\n}";

#[test]
fn test_file_is_test_code() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/foo.test.ts", Language::Typescript, 1);
    assert!(is_test_code(&n, None));
}

#[test]
fn rust_node_inside_cfg_test_module_is_test_code_with_source() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.rs", Language::Rust, 3);
    assert!(is_test_code(&n, Some(SOURCE)));
}

#[test]
fn rust_node_without_source_does_not_infer_cfg_test_module() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.rs", Language::Rust, 3);
    assert!(!is_test_code(&n, None));
}

#[test]
fn non_rust_node_does_not_use_rust_cfg_source() {
    let n = node("1", NodeKind::Function, "helper", "helper", "src/lib.py", Language::Python, 3);
    assert!(!is_test_code(&n, Some(SOURCE)));
}

#[test]
fn blanks_char_raw_string_and_block_comment_braces() {
    let source = [
        "#[cfg(test)]",
        "mod tests {",
        "    const OPEN: char = '{';",
        "    const RAW: &str = r#\"{\"#;",
        "    /* { */",
        "    struct Mock;",
        "}",
        "pub struct After;",
    ]
    .join("\n");
    assert!(in_cfg_test_module(&source, 6));
    assert!(!in_cfg_test_module(&source, 8));
}

#[test]
fn accepts_test_in_cfg_all_but_not_negated_test() {
    let source = [
        "#[cfg(all(test, not(loom)))]",
        "mod tests {",
        "    struct Mock;",
        "}",
        "#[cfg(all(feature = \"sync\", test))]",
        "mod sync_tests {",
        "    struct SyncMock;",
        "}",
        "#[cfg(all(unix, not(test)))]",
        "mod real {",
        "    struct Real;",
        "}",
    ]
    .join("\n");
    assert!(in_cfg_test_module(&source, 3));
    assert!(in_cfg_test_module(&source, 7));
    assert!(!in_cfg_test_module(&source, 11));
}

#[test]
fn excludes_header_and_includes_closing_brace_line() {
    let source = "#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\nfn after() {}";
    assert!(!in_cfg_test_module(source, 2));
    assert!(in_cfg_test_module(source, 3));
    assert!(in_cfg_test_module(source, 4));
    assert!(!in_cfg_test_module(source, 5));
}

#[test]
fn recognises_each_test_segment_case_insensitively() {
    for name in ["TEST", "Tests", "__TESTS__", "Spec", "SPECS", "Testing"] {
        assert!(is_test_scope(name), "{name}");
    }
}

#[test]
fn does_not_match_partial_or_empty_segments() {
    for name in ["", ".::/\\#>", "testing_helper", "contest", "specification"] {
        assert!(!is_test_scope(name), "{name}");
    }
}
