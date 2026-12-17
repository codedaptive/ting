// codechi:test zit
use super::{python_import_bindings, PythonBinding};

fn keys(line: &str, name: &str) -> Option<Vec<String>> {
    python_import_bindings(line, name).map(|found| {
        found
            .into_iter()
            .map(|b| match b {
                PythonBinding::Import { key } => key,
                other => format!("{other:?}"),
            })
            .collect()
    })
}

// Fork name-matcher.ts:650-653: the key names the source and, for `from`, the imported name.
#[test]
fn zut_import_bindings_keys() {
    assert_eq!(
        keys("from a import b as x", "x"),
        Some(vec!["a:b".to_string()])
    );
    assert_eq!(keys("from a import x", "x"), Some(vec!["a:x".to_string()]));
    assert_eq!(
        keys("import a.b as x", "x"),
        Some(vec!["a.b:*".to_string()])
    );
    assert_eq!(keys("import a.b", "a"), Some(vec!["a:*".to_string()]));
}

// Fork name-matcher.ts:647: a star import can bind any name.
#[test]
fn zut_import_bindings_star_is_other() {
    assert_eq!(
        keys("from a import *", "x"),
        Some(vec!["Other".to_string()])
    );
}

// Fork name-matcher.ts:649-652: a part binding another name gives nothing; `import a.b` binds `a`, not `b`.
#[test]
fn zut_import_bindings_other_names_bind_nothing() {
    assert_eq!(keys("from a import y", "x"), Some(Vec::new()));
    assert_eq!(keys("from a import x as y", "x"), Some(Vec::new()));
    assert_eq!(keys("import a.x", "x"), Some(Vec::new()));
}

// Fork name-matcher.ts:649: parentheses, continuation backslashes and line breaks around names are ignored.
#[test]
fn zut_import_bindings_parenthesized_continuation() {
    assert_eq!(
        keys("from a import (\n    y,\n    x,\n)", "x"),
        Some(vec!["a:x".to_string()])
    );
    assert_eq!(
        keys("from a import y, \\\n    x", "x"),
        Some(vec!["a:x".to_string()])
    );
}

// Fork name-matcher.ts:643: a line that is no import statement is not read here.
#[test]
fn zut_import_bindings_not_an_import() {
    assert_eq!(keys("x = important()", "x"), None);
}
