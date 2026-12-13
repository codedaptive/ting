use std::collections::BTreeSet;

use crate::core_entries::core_entries;
use crate::core_entry::CoreEntry;

fn e(symbol: &str, file: &str, line: u32) -> CoreEntry {
    CoreEntry { symbol: symbol.into(), file: file.into(), line }
}

fn zut_core_entries() {
    for (case, text, want) in [
        ("json", "[{\"node\":{\"name\":\"Grammar\",\"filePath\":\"g.swift\",\"startLine\":10,\"updatedAt\":<N>}}]\n--- exit 0 ---\n",
            vec![e("Grammar", "g.swift", 10)]),
        ("mcp text, a repeated entry once", "- run (function) - m.rs:3, 3\n- main (function) - m.rs:44\n--- exit 0 ---\n",
            vec![e("main", "m.rs", 44), e("run", "m.rs", 3)]),
        ("prose", "No results found for \"x\"\n--- exit 0 ---\n", vec![]),
    ] {
        assert_eq!(core_entries(text), want.into_iter().collect::<BTreeSet<_>>(), "{case}");
    }
}

case_table! {
    zut_core_entries,
}
