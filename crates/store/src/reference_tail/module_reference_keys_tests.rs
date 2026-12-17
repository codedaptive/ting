// codechi:test zut
//! Module retry keys prefix import keys, with one exact Python initializer rule.

use super::module_reference_keys;

#[test]
fn retry_keys_module_prefixes_every_raw_import_key_in_order() {
    assert_eq!(
        module_reference_keys("src/pages/Team.tsx"),
        ["module:pages", "module:Team.tsx", "module:Team"]
    );
    assert_eq!(
        module_reference_keys("pages/Team/index.tsx"),
        ["module:Team", "module:index.tsx", "module:index"]
    );
    assert_eq!(module_reference_keys("a/"), ["module:a", "module:"]);
    assert_eq!(module_reference_keys(""), ["module:"]);
}

#[test]
fn retry_keys_only_exact_init_py_adds_the_raw_grandparent_once() {
    for (path, expected) in [
        (
            "app/pkg/sub/__init__.py",
            vec![
                "module:sub",
                "module:__init__.py",
                "module:__init__",
                "module:pkg",
            ],
        ),
        (
            "pkg.v2/sub/__init__.py",
            vec![
                "module:sub",
                "module:__init__.py",
                "module:__init__",
                "module:pkg.v2",
            ],
        ),
        (
            "sub/sub/__init__.py",
            vec!["module:sub", "module:__init__.py", "module:__init__"],
        ),
        (
            "/sub/__init__.py",
            vec!["module:sub", "module:__init__.py", "module:__init__"],
        ),
        (
            "pkg/sub/__init__.pyi",
            vec!["module:sub", "module:__init__.pyi", "module:__init__"],
        ),
        (
            "pkg/sub/__init__.py/",
            vec!["module:__init__.py", "module:__init__", "module:"],
        ),
        (
            "pkg/__init__.py",
            vec!["module:pkg", "module:__init__.py", "module:__init__"],
        ),
    ] {
        assert_eq!(module_reference_keys(path), expected, "{path}");
    }
}
