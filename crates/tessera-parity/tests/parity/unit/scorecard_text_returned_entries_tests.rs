use crate::scorecard::ReturnedEntry;
use crate::scorecard::text_returned_entries;

fn entry(symbol: &str, file: &str, line: u32, confidence: Option<f64>, name_only: bool) -> ReturnedEntry {
    ReturnedEntry { symbol: symbol.into(), file: file.into(), line, confidence, name_only }
}

fn zut_text_returned_entries() {
    for (case, text, want) in [
        ("marked list items", "- a (function) - a.rs:12 [name only]\n- b (function) - b.rs:8 [low confidence 0.7]\n- c (function) - c.rs:3 [name only] [low confidence 0.6]\n--- exit 0 ---\n- d (function) - d.rs:1\n", vec![entry("a", "a.rs", 12, None, true), entry("b", "b.rs", 8, Some(0.7), false), entry("c", "c.rs", 3, Some(0.6), true)]),
        ("marked trail", "**Calls →** a (a.rs:1, 2), b (b.rs:3) [name only] [low confidence 0.7]\n", vec![entry("a", "a.rs", 1, Some(0.7), true), entry("a", "a.rs", 2, Some(0.7), true), entry("b", "b.rs", 3, Some(0.7), true)]),
        ("uncertain and unmarked", "- a (function) - a.rs:1 [reached only through uncertain edges]\n- b (function) - b.rs:2\n", vec![entry("a", "a.rs", 1, None, false), entry("b", "b.rs", 2, None, false)]),
        ("line exceeds u32", "- a (function) - a.rs:99999999999\n- b (function) - b.rs:2\n", vec![entry("b", "b.rs", 2, None, false)]),
    ] {
        assert_eq!(text_returned_entries(text), want, "{case}");
    }
}

case_table! {
    zut_text_returned_entries,
}
