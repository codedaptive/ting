// codechi:test zut
use super::render_symbols_in_text::render_symbols_in_text;
use serde_json::json;

#[test]
fn zut_render_symbols_in_text() {
    let rows = [
        (
            json!({"file": "src/a.ts", "hash": "h1", "symbols": [
                {"id": "src/a.ts::alpha", "name": "alpha", "kind": "function", "start_line": 1, "end_line": 1, "start_byte": 0, "end_byte": 37},
                {"id": "src/a.ts::beta", "name": "beta", "kind": "function"}
            ]}),
            "src/a.ts\nhash h1\n1-1  function alpha  src/a.ts::alpha  bytes 0-37\nfunction beta  src/a.ts::beta\n",
        ),
        (
            json!({"file": "empty.ts", "hash": "h2", "symbols": []}),
            "empty.ts\nhash h2\nNo symbols found in the index for empty.ts\n",
        ),
        (
            json!({"file": "a.ts", "hash": "h3", "stale": true, "symbols": []}),
            "a.ts\nhash h3\nStale: a.ts\n",
        ),
        (
            json!({"file": "notes.txt", "hash": "h4", "not_indexed": "Ting does not index this kind of file.", "symbols": []}),
            "notes.txt\nhash h4\nTing does not index this kind of file.\n",
        ),
        (
            json!({"file": "nope.ts", "symbols": [], "not_found": "No file \"nope.ts\" in /r."}),
            "No file \"nope.ts\" in /r.\n",
        ),
        (
            json!({"file": "e.ts", "hash": "h5", "symbols": [], "indexState": [{"revision": null, "writes": 1}]}),
            "e.ts\nhash h5\nNo symbols found in the index for e.ts\nIndex: no revision write 1\n",
        ),
    ];
    for (answer, want) in rows {
        assert_eq!(render_symbols_in_text(&answer), want, "{answer}");
    }
}
