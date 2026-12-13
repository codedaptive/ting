use serde_json::json;
use crate::scorecard::json_returned_entries;
use crate::scorecard::ReturnedEntry;

fn entry(symbol: &str, file: &str, line: u32, confidence: Option<f64>, name_only: bool) -> ReturnedEntry {
    ReturnedEntry { symbol: symbol.into(), file: file.into(), line, confidence, name_only }
}

fn zut_json_returned_entries() {
    for (case, input, want) in [
        ("nested entries and marks", json!({"items": [{"name":"a", "filePath":"a.rs", "startLine":3, "confidence":0.7, "nameOnly":true}, {"name":"b", "path":"b.rs", "span":"L4-L8", "confidence":"low", "nameOnly":false}]}),
            vec![entry("a", "a.rs", 3, Some(0.7), true), entry("b", "b.rs", 4, None, false)]),
        ("missing marks", json!({"name":"x", "filePath":"x.rs", "startLine":2}), vec![entry("x", "x.rs", 2, None, false)]),
        ("parent and child entries", json!({"name":"p", "filePath":"p.rs", "startLine":1, "children":[{"name":"c", "filePath":"c.rs", "startLine":2}]}),
            vec![entry("p", "p.rs", 1, None, false), entry("c", "c.rs", 2, None, false)]),
    ] {
        assert_eq!(json_returned_entries(&input), want, "{case}");
    }
}

case_table! {
    zut_json_returned_entries,
}
