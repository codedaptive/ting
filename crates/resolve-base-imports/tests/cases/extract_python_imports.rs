//! `extract_python_imports`, through `extract_import_mappings`: the names a Python file imports.

use resolve_base_imports::extract_import_mappings;
use ::shared_model::Language;

fn python_mappings(source: &str) -> Vec<(String, String, String, bool, bool, Option<String>)> {
    extract_import_mappings("main.py", source, Language::Python)
        .into_iter()
        .map(|m| {
            (
                m.local_name,
                m.exported_name,
                m.source,
                m.is_default,
                m.is_namespace,
                m.resolved_path,
            )
        })
        .collect()
}

fn python_mapping(
    local: &str,
    exported: &str,
    source: &str,
    namespace: bool,
) -> (String, String, String, bool, bool, Option<String>) {
    (
        local.into(),
        exported.into(),
        source.into(),
        false,
        namespace,
        None,
    )
}

#[test]
fn python_imports_keep_source_order_and_scope() {
    assert_eq!(
        python_mappings("from .impl import bar as renamed, baz\n"),
        [
            python_mapping("renamed", "bar", ".impl", false),
            python_mapping("baz", "baz", ".impl", false)
        ]
    );
    assert_eq!(
        python_mappings("from .more import *\nfrom . import certs\n"),
        [python_mapping("certs", "certs", ".", false)]
    );
    assert_eq!(
        python_mappings("from x import (\n    a,\n    b as c,\n)\n"),
        [
            python_mapping("a", "a", "x", false),
            python_mapping("c", "b", "x", false)
        ]
    );
    assert_eq!(
        python_mappings("def run():\n    from pkg import foo\n"),
        [python_mapping("foo", "foo", "pkg", false)]
    );
    assert_eq!(
        python_mappings("import a.b.c\nimport a.b as x, os\n"),
        [
            python_mapping("c", "*", "a.b.c", true),
            python_mapping("x", "*", "a.b", true),
            python_mapping("os", "*", "os", true)
        ]
    );
    assert!(python_mappings("def run():\n    import y\n").is_empty());
    assert!(
        python_mappings("# from pkg import ghost\n\"\"\"\nfrom pkg import ghost\n\"\"\"\n")
            .is_empty()
    );
}
