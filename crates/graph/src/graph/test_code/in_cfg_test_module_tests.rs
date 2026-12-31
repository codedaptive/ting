// codechi:test zut
use super::in_cfg_test_module;

#[test]
fn zut_finds_lines_inside_a_cfg_test_module_but_not_outside() {
    let source = [
        "pub struct A;",
        "#[cfg(test)]",
        "#[allow(dead_code)]",
        "mod tests {",
        "    struct Mock { x: u8 }",
        "    fn braces() { let _ = \"{\"; }",
        "}",
        "pub struct B;",
        "#[cfg(not(test))]",
        "mod real { pub struct C; }",
    ]
    .join("\n");
    assert!(!in_cfg_test_module(&source, 1));
    assert!(in_cfg_test_module(&source, 5));
    assert!(in_cfg_test_module(&source, 6));
    assert!(!in_cfg_test_module(&source, 8));
    assert!(!in_cfg_test_module(&source, 10));
}

#[test]
fn zut_blanks_char_raw_string_and_block_comment_braces() {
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
fn zut_accepts_test_in_cfg_all_but_not_negated_test() {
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
fn zut_excludes_header_and_includes_closing_brace_line() {
    let source = "#[cfg(test)]\nmod tests {\n    fn helper() {}\n}\nfn after() {}";
    assert!(!in_cfg_test_module(source, 2));
    assert!(in_cfg_test_module(source, 3));
    assert!(in_cfg_test_module(source, 4));
    assert!(!in_cfg_test_module(source, 5));
}

#[test]
fn zut_blanks_line_comment_and_string_closing_braces() {
    let source = "#[cfg(test)]\nmod tests {\n    // }\n    const S: &str = \"}\";\n    fn helper() {}\n}\nfn after() {}";
    assert!(in_cfg_test_module(source, 5));
    assert!(!in_cfg_test_module(source, 7));
}
