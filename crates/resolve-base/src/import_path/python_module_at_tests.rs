// codechi:test zit
//! `python_module_at`: a package beats a module; a bare directory is no module.

use super::python_module_at::python_module_at;
use super::test_fixture::python_index as index;

#[test]
fn zut_package_beats_module_and_directory_is_not_a_module() {
    // import-resolver.ts:820-824
    let i = index(&["pkg.py", "pkg/__init__.py", "ns/child.py"], &[]);
    assert_eq!(python_module_at("pkg", &i).as_deref(), Some("pkg/__init__.py"));
    assert_eq!(python_module_at("ns", &i), None);
    assert_eq!(python_module_at("ns/child", &i).as_deref(), Some("ns/child.py"));
}
