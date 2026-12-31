// codechi:test rit
use super::module_path_json;
use ::resolve::ModulePath;
use serde_json::{json, Value};

fn found(path: &str, crate_name: Option<&str>, parent: Option<&str>) -> ModulePath {
    ModulePath {
        module_path: path.to_string(),
        crate_name: crate_name.map(str::to_string),
        parent: parent.map(str::to_string),
    }
}

#[test]
fn zut_module_path_json() {
    let nested = found("crate::a::b", Some("my_lib"), Some("src/a.rs"));
    let python = found("pkg.mod", None, None);
    let rows: [(&str, Option<&str>, &str, Option<&ModulePath>, Value); 3] = [
        (
            "src/a/b.rs",
            Some("ab12"),
            "rust",
            Some(&nested),
            json!({"file": "src/a/b.rs", "hash": "ab12", "language": "rust", "module_path": "crate::a::b",
                   "crate": "my_lib", "parent": "src/a.rs"}),
        ),
        (
            "pkg/mod.py",
            None,
            "python",
            Some(&python),
            json!({"file": "pkg/mod.py", "hash": null, "language": "python", "module_path": "pkg.mod",
                   "crate": null, "parent": null}),
        ),
        (
            "src/orphan.rs",
            Some("cd34"),
            "rust",
            None,
            json!({"file": "src/orphan.rs", "hash": "cd34", "language": "rust", "module_path": null}),
        ),
    ];
    for (file, hash, language, module, expected) in rows {
        let mut answer = module_path_json(file, hash, language, module);
        if module.is_none() {
            let words = answer.as_object_mut().and_then(|keys| keys.remove("not_found"));
            assert!(words.as_ref().and_then(Value::as_str).is_some_and(|s| !s.is_empty()), "{file}");
        }
        assert_eq!(answer, expected, "{file}");
    }
}
