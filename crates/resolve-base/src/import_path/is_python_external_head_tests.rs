// codechi:test zut
//! `is_python_external_head`: the standard-library heads of import-resolver.ts:1322-1328.

use super::is_python_external_head::is_python_external_head;

#[test]
fn zut_each_stdlib_head_is_external_alone_or_dotted() {
    for head in ["os", "sys", "json", "re", "math", "datetime", "collections", "typing", "pathlib", "logging"] {
        assert!(is_python_external_head(head), "{head}");
        assert!(is_python_external_head(&format!("{head}.sub")), "{head}.sub");
    }
}

#[test]
fn zut_project_relative_and_lookalike_specifiers_are_not_external() {
    for specifier in ["pkg.os", ".os", "..re", "", "osx", "regex", "pkg.ledger"] {
        assert!(!is_python_external_head(specifier), "{specifier}");
    }
}
