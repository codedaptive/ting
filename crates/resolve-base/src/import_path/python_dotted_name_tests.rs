// codechi:test zit
use super::python_dotted_name::python_dotted_name;
use super::test_fixture::python_index;

#[test]
fn dotted_names_below_the_longest_root() {
    let index = python_index(
        &["pkg/__init__.py", "pkg/sub/leaf.py", "svc/app/__init__.py", "svc/app/views.py", "__init__.py"],
        &["svc/pyproject.toml"],
    );
    let rows: &[(&str, Option<&str>)] = &[
        ("pkg/__init__.py", Some("pkg")),
        ("pkg/sub/leaf.py", Some("pkg.sub.leaf")),
        ("pkg/not_yet.py", Some("pkg.not_yet")),
        ("svc/app/views.py", Some("app.views")),
        ("svc/app/__init__.py", Some("app")),
        ("__init__.py", None),
        ("pkg/data.txt", None),
    ];
    for &(file, expected) in rows {
        assert_eq!(python_dotted_name(file, &index).as_deref(), expected, "{file}");
    }
}
