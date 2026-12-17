// codechi:test zut
use super::render_imports_text::render_imports_text;
use serde_json::json;

#[test]
fn zut_render_imports_text() {
    let rows = [
        (
            json!({"file": "src/lib.rs", "hash": "h1", "stale": false,
                   "imports": [
                       {"line": 2, "text": "use crate::a::double;", "names": ["double"], "from": "crate::a"},
                       {"line": 3, "text": "use std::{\n    fmt,\n    io,\n};", "names": ["fmt", "io"], "from": "std"},
                       {"line": 7, "text": "use {x, y};", "names": ["x", "y"], "from": ""},
                       {"line": 9, "text": "import a, b", "names": ["a", "b"], "from": null}
                   ],
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/lib.rs\nhash h1\n\
2  use crate::a::double;\n    from \"crate::a\"\n    names double\n\
3  use std::{\n    fmt,\n    io,\n};\n    from \"std\"\n    names fmt, io\n\
7  use {x, y};\n    from \"\"\n    names x, y\n\
9  import a, b\n    from null\n    names a, b\n\
Index: r1 write 2\n",
        ),
        (
            json!({"file": "src/a.rs", "hash": "h2", "stale": true, "imports": [],
                   "indexState": [{"folder": "/r", "revision": "r1", "writes": 2}]}),
            "src/a.rs\nhash h2\nStale: src/a.rs\nIndex: r1 write 2\n",
        ),
        (
            json!({"file": "src/c.rs", "hash": "h3", "stale": false, "imports": []}),
            "src/c.rs\nhash h3\nNo import statements found in src/c.rs\n",
        ),
        (
            json!({"file": "notes.txt", "hash": "h4", "stale": false, "not_indexed": "Ting does not index this kind of file.",
                   "imports": []}),
            "notes.txt\nhash h4\nTing does not index this kind of file.\n",
        ),
        (
            json!({"file": "gone.rs", "imports": [], "not_found": "No file \"gone.rs\" in /r."}),
            "No file \"gone.rs\" in /r.\n",
        ),
        (json!({"unsupported": "not supported for go yet"}), "not supported for go yet\n"),
    ];
    for (answer, want) in rows {
        assert_eq!(render_imports_text(&answer), want, "{answer}");
    }
}
