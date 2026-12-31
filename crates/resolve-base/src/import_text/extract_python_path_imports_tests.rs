use super::extract_import_mappings;
use ::shared::Language;

#[test]
fn zut_rule_70_module_requires_an_earlier_matching_module_scope_spec() {
    let spec = "s = importlib.util.spec_from_file_location('task', 'task.py')";
    let load = "alias = importlib.util.module_from_spec(s)";
    for source in [
        format!("{load}\n{spec}"),
        format!("{spec}\nalias = importlib.util.module_from_spec(other)"),
        format!("{spec}\nalias = util.module_from_spec(s)"),
        format!("{spec}\nalias = importlib.util.module_from_spec(s).other()"),
        format!("{spec}\nalias = importlib.util.module_from_spec(s.other)"),
        format!("{spec}\ns = unknown\n{load}"),
        format!("{spec}\ns = importlib.util.spec_from_file_location('x', unknown)\n{load}"),
        format!("{spec}\ndel s\n{load}"),
        format!("{spec}\nobj.{load}"),
        format!("{spec}\ndef f():\n    {load}"),
        format!("def f():\n    {spec}\n{load}"),
        format!("s = other.spec_from_file_location('task', 'task.py')\n{load}"),
        format!("# {spec}\n{load}"),
        format!("\"\"\"\n{spec}\n\"\"\"\n{load}"),
        format!("text = \"{spec}\"\n{load}"),
        format!("{spec}\ntext = '{load}'"),
    ] {
        assert!(extract_import_mappings("main.py", &source, Language::Python).is_empty(), "{source}");
    }
}

#[test]
fn zut_rule_70_location_must_end_in_literal_python_path_pieces() {
    for location in [
        "unknown",
        "loader=ROOT / 'x.py'",
        "ROOT / 'x.py' / name",
        "ROOT / f'{name}.py'",
        "ROOT / ('x' + '.py')",
        "'x.py' + suffix",
        "'x.py.txt'",
        "'not.py/other'",
        "ROOT // 'x.py'",
        "Path(other).with_name('x.py')",
        "Path(__file__).with_name(name)",
        "Path(__file__).with_name('pkg/x.py')",
        "join('pkg', 'x.py')",
    ] {
        let source = format!(
            "s = importlib.util.spec_from_file_location('x.py', {location})\nm = importlib.util.module_from_spec(s)"
        );
        assert!(extract_import_mappings("main.py", &source, Language::Python).is_empty(), "{location}");
    }
}
