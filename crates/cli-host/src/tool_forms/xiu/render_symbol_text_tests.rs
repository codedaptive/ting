// codechi:test zut
use super::render_symbol_text::render_symbol_text;
use serde_json::json;

#[test]
fn zut_render_symbol_text() {
    let rows = [
        (
            json!({"id": "src/a.ts::alpha", "name": "alpha", "kind": "function", "file": "src/a.ts",
                   "start_line": 1, "end_line": 1, "start_byte": 0, "end_byte": 37, "hash": "h1",
                   "source": "export function alpha() {\n  return 1;\n}"}),
            "src/a.ts::alpha\nfunction alpha  src/a.ts:1-1  bytes 0-37\nhash h1\n\nexport function alpha() {\n  return 1;\n}\n",
        ),
        (
            json!({"id": "a::b", "name": "b", "kind": "method", "file": "a.rs", "hash": "h2", "stale": true}),
            "a::b\nmethod b\nhash h2\nStale: a.rs\n",
        ),
        (
            json!({"id": "a::c", "name": "c", "kind": "class", "file": "a.rs", "start_line": 3, "end_line": 9,
                   "hash": "h3", "source": "class C {}\n", "indexState": [{"revision": "r1", "writes": 4}]}),
            "a::c\nclass c  a.rs:3-9\nhash h3\n\nclass C {}\nIndex: r1 write 4\n",
        ),
        (
            json!({"candidates": [
                {"id": "a.ts::x", "name": "x", "kind": "function", "file": "a.ts", "start_line": 2, "end_line": 4, "hash": "h"},
                {"id": "b.ts::x", "name": "x", "kind": "variable", "file": "b.ts", "hash": "h", "stale": true}
            ]}),
            "Several symbols match; ask again with an id:\n  a.ts::x  function  a.ts:2-4\n  b.ts::x  variable\nStale: b.ts\n",
        ),
        (
            json!({"candidates": [], "not_found": "No symbol named \"zz\" in the index."}),
            "No symbol named \"zz\" in the index.\n",
        ),
        (
            json!({"id": "notes.txt::n", "file": "notes.txt", "hash": "h4", "not_indexed": "Ting does not index this kind of file."}),
            "notes.txt::n\nnotes.txt: Ting does not index this kind of file.\nhash h4\n",
        ),
        (
            json!({"id": "a.ts::gone", "file": "a.ts", "hash": "h5", "stale": true}),
            "a.ts::gone\nhash h5\nStale: a.ts\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_symbol_text(&answer), want, "{answer}");
    }
}
