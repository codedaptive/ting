// codechi:test zut
//! `extract_python_imports`, through `extract_import_mappings`: the names a Python file imports.

use super::extract_import_mappings;
use ::shared::Language;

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
fn zut_rule_70_path_alias_is_a_namespace_distinct_from_a_dotted_import() {
    let mappings = python_mappings(
        "import task.py as ordinary\ns = importlib.util.spec_from_file_location('other', 'task.py')\nloaded = importlib.util.module_from_spec(s)\n",
    );
    assert_eq!(mappings.len(), 2);
    assert!(mappings.contains(&python_mapping("ordinary", "*", "task.py", true)));
    let loaded = mappings.iter().find(|m| m.0 == "loaded").unwrap();
    let path = loaded.2.rsplit_once(':').map(|(_, path)| path);
    assert_eq!((loaded.0.as_str(), path), ("loaded", Some("task.py")));
    assert_eq!((loaded.1.as_str(), loaded.3, loaded.4, &loaded.5), ("*", false, true, &None));
}

#[test]
fn zut_python_chase_from_import_binds_its_name() {
    assert_eq!(
        python_mappings("from pkg import foo\n"),
        [python_mapping("foo", "foo", "pkg", false)]
    );
}

#[test]
fn zut_python_chase_relative_from_imports_keep_alias_and_order() {
    assert_eq!(
        python_mappings("from .impl import bar as renamed, baz\n"),
        [
            python_mapping("renamed", "bar", ".impl", false),
            python_mapping("baz", "baz", ".impl", false)
        ]
    );
}

#[test]
fn zut_python_chase_star_is_not_a_binding_but_dot_import_is() {
    assert_eq!(
        python_mappings("from .more import *\nfrom . import certs\n"),
        [python_mapping("certs", "certs", ".", false)]
    );
}

#[test]
fn zut_python_chase_parenthesized_from_imports_span_lines() {
    assert_eq!(
        python_mappings("from x import (\n    a,\n    b as c,\n)\n"),
        [
            python_mapping("a", "a", "x", false),
            python_mapping("c", "b", "x", false)
        ]
    );
}

#[test]
fn zut_python_chase_indented_from_import_is_read() {
    assert_eq!(
        python_mappings("def run():\n    from pkg import foo\n"),
        [python_mapping("foo", "foo", "pkg", false)]
    );
}

#[test]
fn zut_python_chase_module_imports_bind_namespaces() {
    assert_eq!(
        python_mappings("import a.b.c\nimport a.b as x, os\n"),
        [
            python_mapping("c", "*", "a.b.c", true),
            python_mapping("x", "*", "a.b", true),
            python_mapping("os", "*", "os", true)
        ]
    );
}

#[test]
fn zut_python_chase_indented_module_import_is_not_read() {
    assert!(python_mappings("def run():\n    import y\n").is_empty());
}

#[test]
fn zut_python_chase_comment_and_docstring_imports_are_not_read() {
    assert!(
        python_mappings("# from pkg import ghost\n\"\"\"\nfrom pkg import ghost\n\"\"\"\n")
            .is_empty()
    );
}
