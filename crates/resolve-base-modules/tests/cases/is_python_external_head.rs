//! `is_python_external_head`: the standard-library heads of import-resolver.ts:1322-1328.

use resolve_base_modules::is_python_external_head;

#[test]
fn only_standard_library_heads_are_external() {
    for head in ["os", "sys", "json", "re", "math", "datetime", "collections", "typing", "pathlib", "logging",
        "signal", "dataclasses", "ctypes", "importlib", "sqlite3", "subprocess", "unittest"] {
        assert!(is_python_external_head(head), "{head}");
        assert!(is_python_external_head(&format!("{head}.sub")), "{head}.sub");
    }
    for specifier in ["pkg.os", ".os", "..re", "", "osx", "regex", "pkg.ledger", ".signal", "ctypes_local"] {
        assert!(!is_python_external_head(specifier), "{specifier}");
    }
}
