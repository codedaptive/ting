use std::collections::BTreeSet;

use serde_json::json;

use crate::core_entry::CoreEntry;
use crate::json_core_entries::json_core_entries;

fn e(symbol: &str, file: &str, line: u32) -> CoreEntry {
    CoreEntry { symbol: symbol.into(), file: file.into(), line }
}

fn zut_json_core_entries() {
    for (case, json, want) in [
        ("search node", json!([{"node": {"name": "CodexMemoryStore", "filePath": "a.swift", "startLine": 110}, "score": 3.0}]),
            vec![e("CodexMemoryStore", "a.swift", 110)]),
        ("callers targets and callers, one repeated", json!({"symbol": "x",
            "targets": [{"name": "x", "filePath": "a.rs", "startLine": 4}],
            "definitions": [{"definition": {"name": "x", "filePath": "a.rs", "startLine": 4},
                "callers": [{"name": "main", "filePath": "m.rs", "startLine": 15}]}]}),
            vec![e("main", "m.rs", 15), e("x", "a.rs", 4)]),
        ("blast seeds and module symbols", json!({"seeds": [{"name": "run", "path": "u.rs", "span": "L187-L191"}],
            "modules": [{"name": "area", "symbols": [{"name": "pick", "path": "p.swift", "span": "L44-L69"}]}]}),
            vec![e("pick", "p.swift", 44), e("run", "u.rs", 187)]),
        ("no name, string line, bad span", json!([{"filePath": "a.rs", "startLine": 1},
            {"name": "n", "filePath": "a.rs", "startLine": "1"}, {"name": "s", "path": "b.rs", "span": "44"},
            {"name": "c", "path": "c.rs"}]), vec![]),
        ("a status document", json!({"nodeCount": 3, "languages": ["rust"]}), vec![]),
    ] {
        assert_eq!(json_core_entries(&json), want.into_iter().collect::<BTreeSet<_>>(), "{case}");
    }
}

case_table! {
    zut_json_core_entries,
}
