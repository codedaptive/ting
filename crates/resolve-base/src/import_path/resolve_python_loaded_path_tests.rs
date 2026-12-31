use super::resolve_python_loaded_path;
use super::test_fixture::python_index;

#[test]
fn zut_rule_70_loaded_path_requires_unique_indexed_components_or_exact_sibling() {
    let index = python_index(
        &[
            "pkg/test.py",
            "pkg/x.py",
            "lib/share/x.py",
            "lib/elsewhere.py",
            "other/reshare/x.py",
            "other/share/notx.py",
            "top.py",
            "one/dup.py",
            "dup.py",
        ],
        &["pkg/disk.py"],
    );
    for (location, expected) in [
        ("share/x.py", Some("lib/share/x.py")),
        ("lib/share/x.py", Some("lib/share/x.py")),
        ("top.py", Some("top.py")),
        ("elsewhere.py", Some("lib/elsewhere.py")),
        ("hare/x.py", None),
        ("where.py", None),
        ("dup.py", None),
        ("x.py", None),
        ("./x.py", Some("pkg/x.py")),
        ("./elsewhere.py", None),
        ("disk.py", None),
        ("./disk.py", None),
    ] {
        assert_eq!(
            resolve_python_loaded_path(location, "pkg/test.py", &index).as_deref(),
            expected,
            "{location}"
        );
    }
}
