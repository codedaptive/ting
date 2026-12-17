// codechi:test zit
//! `python_module_under`: every prefix of a dotted path must be a package.

use super::python_module_under::python_module_under;
use super::test_fixture::python_index as index;

#[test]
fn zut_prefix_requires_package_or_namespace_not_plain_module() {
    // import-resolver.ts:833-842
    let i = index(&["pkg/__init__.py", "pkg/sub.py", "pkg/sub/x.py", "ns/x.py"], &[]);
    assert_eq!(python_module_under("", "pkg/sub/x", &i), None);
    assert_eq!(python_module_under("", "ns/x", &i).as_deref(), Some("ns/x.py"));
    assert_eq!(python_module_under("", "missing/x", &i), None);
}
