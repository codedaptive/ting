// codechi:test zut
use super::pytest_python_paths::pytest_python_paths;
use std::collections::HashMap;

#[test]
fn pytest_config_paths() {
    for (label, files, expected) in [
        (
            "ordered union and normalized duplicates",
            HashMap::from([
                ("s/pyproject.toml", "[tool.pytest.ini_options]\npythonpath = [\n 'lib', # 'skip'\n \"other dir\",\n]"),
                ("s/pytest.ini", "[pytest]\npythonpath = ./lib/ a\n  b c\naddopts = -q"),
                ("s/tox.ini", "[pytest]\npythonpath =\n  d\n  e"),
                ("s/setup.cfg", "[tool:pytest]\npythonpath = c f"),
            ]),
            vec!["s/lib", "s/other dir", "s/a", "s/b", "s/c", "s/d", "s/e", "s/f"],
        ),
        (
            "string and invalid roots",
            HashMap::from([("s/pyproject.toml", "[tool.pytest.ini_options]\npythonpath = 'one two /abs .. .' ")]),
            vec!["s/one", "s/two"],
        ),
        (
            "wrong sections",
            HashMap::from([
                ("s/pytest.ini", "[other]\npythonpath = bad"),
                ("s/setup.cfg", "[pytest]\npythonpath = bad"),
            ]),
            vec![],
        ),
    ] {
        let roots = pytest_python_paths("s", &|path| files.get(path).map(|s| s.to_string()));
        assert_eq!(roots, expected, "{label}");
    }
}
