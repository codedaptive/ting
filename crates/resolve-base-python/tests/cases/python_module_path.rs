use resolve_base_python::python_module_path;

// Fork import-resolver.ts:3742-3743, name-matcher.ts:1225: a namespace import names its source, whatever the name.
#[test]
fn zut_namespace_import_names_its_source() {
    assert_eq!(python_module_path("a.b", "*", true), "a.b");
    assert_eq!(python_module_path("a.b", "m", true), "a.b");
}

#[test]
fn zut_named_source_joins_with_a_dot() {
    assert_eq!(python_module_path(".pkg", "mod", false), ".pkg.mod");
    assert_eq!(python_module_path("pkg", "mod", false), "pkg.mod");
    assert_eq!(python_module_path("a.b", "mod", false), "a.b.mod");
}

// An empty source is not all dots: the `/^\.+$/` pattern needs one dot at least.
#[test]
fn zut_empty_source_joins_with_a_dot() {
    assert_eq!(python_module_path("", "mod", false), ".mod");
}
