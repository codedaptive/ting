//! mcp_text_entries' core-answer shapes: impact, blast, callers target headings and node members.
use serde_json::json;

use crate::mcp_text_entries::mcp_text_entries;

fn zut_mcp_text_entries_core_shapes() {
    let e = |name: &str, kind: Option<&str>, path: &str, line: &str| {
        let mut v = json!({"name": name, "filePath": path, "line": line});
        if let Some(kind) = kind { v["kind"] = json!(kind); }
        v
    };
    for (case, text, want) in [
        ("impact groups", "**Impact: \"T\" affects 3 symbols**\n\n**a/T.swift:**\nT:110, save:117\n\n**b/U.swift:**\nrun:53, +2 more\n--- exit 0 ---\n",
            vec![e("T", None, "a/T.swift", "110"), e("save", None, "a/T.swift", "117"), e("run", None, "b/U.swift", "53")]),
        ("blast text", "pick — 2 symbols in 1 file\n  references ← pick (a/P.swift:L44-L69) [depth 1]\n  calls ← run (a/R.swift:L62-L647) [depth 2]\n",
            vec![e("pick", None, "a/P.swift", "44"), e("run", None, "a/R.swift", "62")]),
        ("blast markdown list", "**pick** — 1 symbols in 1 files\n\n- `a/P.swift:L44-L69` — pick (references, depth 1)\n",
            vec![e("pick", None, "a/P.swift", "44")]),
        ("blast markdown table", "| Can be affected | Symbols | Nearest hop | Reached from |\n| --- | --: | --- | --- |\n| pick | 5 | `a/P.swift:L44-L69` pick — references, depth 1 | MCPClients |\n| _1 smaller area_ | 1 | t… | see below |\n",
            vec![e("pick", None, "a/P.swift", "44")]),
        ("callers target heading and its callers", "**Callers of x — 2 distinct definitions (narrow with `file`)**\n\n**S::x** (method) — a/S.swift:444\n- y (method) - a/S.swift:97, 165\n",
            vec![e("S::x", Some("method"), "a/S.swift", "444"), e("y", Some("method"), "a/S.swift", "97"), e("y", Some("method"), "a/S.swift", "165")]),
        ("node members after the location", "**T** (enum)\n\n**Location:** a/T.swift:110\n\n**Members (2):**\n\n- load (method):111\n- detected (method):79 — `(&self, home: &Path) -> bool`\n",
            vec![e("T", Some("enum"), "a/T.swift", "110"), e("load", Some("method"), "a/T.swift", "111"), e("detected", Some("method"), "a/T.swift", "79")]),
        ("members without a location", "**Members (1):**\n- load (method):111\n", vec![]),
    ] {
        assert_eq!(mcp_text_entries(text), want, "{case}");
    }
}

case_table! {
    zut_mcp_text_entries_core_shapes,
}
