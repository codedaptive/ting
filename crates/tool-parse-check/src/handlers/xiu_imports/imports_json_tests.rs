// codechi:test rit
use super::imports_json;
use ::extract::xiu_reads::ImportStatement;
use serde_json::{json, Value};

fn statement(line: u32, text: &str, names: &[&str], from: Option<&str>) -> ImportStatement {
    ImportStatement {
        line,
        text: text.to_string(),
        names: names.iter().map(|name| name.to_string()).collect(),
        from: from.map(str::to_string),
    }
}

#[test]
fn zut_imports_json() {
    let python = [
        statement(1, "from ..pkg import a, b as c", &["a", "b as c"], Some("..pkg")),
        statement(3, "import a.b", &["a.b"], None),
    ];
    let rust = [statement(2, "use regex;", &["regex"], Some(""))];
    let rows: [(&str, Option<&str>, bool, Option<&str>, &[ImportStatement], Value); 5] = [
        (
            "pkg/mod.py",
            Some("ab12"),
            false,
            None,
            &python,
            json!({"file": "pkg/mod.py", "hash": "ab12", "stale": false, "imports": [
                {"line": 1, "text": "from ..pkg import a, b as c", "names": ["a", "b as c"], "from": "..pkg"},
                {"line": 3, "text": "import a.b", "names": ["a.b"], "from": null}
            ]}),
        ),
        (
            "src/lib.rs",
            Some("ab12"),
            false,
            None,
            &rust,
            json!({"file": "src/lib.rs", "hash": "ab12", "stale": false, "imports": [
                {"line": 2, "text": "use regex;", "names": ["regex"], "from": ""}
            ]}),
        ),
        (
            "src/lib.rs",
            Some("ab12"),
            true,
            None,
            &[],
            json!({"file": "src/lib.rs", "hash": "ab12", "stale": true, "imports": []}),
        ),
        (
            "notes.txt",
            Some("ab12"),
            false,
            Some("not indexed"),
            &[],
            json!({"file": "notes.txt", "hash": "ab12", "stale": false, "not_indexed": "not indexed", "imports": []}),
        ),
        (
            "src/gone.rs",
            None,
            true,
            None,
            &[],
            json!({"file": "src/gone.rs", "hash": null, "stale": true, "imports": []}),
        ),
    ];
    for (file, hash, stale, not_indexed, imports, expected) in rows {
        assert_eq!(imports_json(file, hash, stale, not_indexed, imports), expected, "{file} stale {stale}");
    }
}
