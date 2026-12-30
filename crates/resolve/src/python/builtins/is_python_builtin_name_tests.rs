use super::is_python_builtin_name;

#[test]
fn zut_builtin_name_takes_builtins_and_runtime_dunders_but_no_custom_name() {
    let rows = [
        ("str", true),
        ("object", true),
        ("print", true),
        ("ValueError", true),
        ("True", true),
        ("__name__", true),
        ("__file__", true),
        ("__import__", true),
        ("__host__", false),
        ("__version__", false),
        ("__", false),
        ("host", false),
        ("Print", false),
        ("prin", false),
    ];
    for (name, expected) in rows {
        assert_eq!(is_python_builtin_name(name), expected, "{name}");
    }
}
