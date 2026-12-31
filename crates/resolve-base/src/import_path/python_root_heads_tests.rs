// codechi:test zit
//! `python_root_heads`: the roots providing a top-level name, concrete and namespace.

use super::python_root_heads::python_root_heads;
use super::test_fixture::python_index as index;

#[test]
fn zut_heads_classify_concrete_and_namespace_roots() {
    // import-resolver.ts:845-865
    let i = index(&["a/widget/__init__.py", "b/widget/sub.py"], &["a/pyproject.toml", "b/setup.cfg"]);
    let (concrete, namespace) = python_root_heads("widget", &i);
    assert_eq!(concrete, vec!["a".to_string()]);
    assert_eq!(namespace, vec!["b".to_string()]);
    assert_eq!(python_root_heads("missing", &i), (vec![], vec![]));
}
