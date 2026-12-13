use crate::said_none::said_none;

fn zut_said_none() {
    let mut failures = Vec::new();
    for (case, text, want) in [
        ("no results", "No results found for \"x\"\n--- exit 0 ---\n", true),
        ("CLI glyph", "ℹ No results found for \"x\"\n--- exit 0 ---\n", true),
        ("ASCII glyph", "[i] No results found for \"x\"\n--- exit 0 ---\n", true),
        ("symbol not found", "Symbol \"x\" not found in the codebase\n--- exit 0 ---\n", true),
        ("symbol not in the index", "No symbol \"x\" found in the index\n--- exit 0 ---\n", true),
        ("empty array", "[]\n--- exit 0 ---\n", true),
        ("empty object", "{}\n--- exit 0 ---\n", true),
        ("object of empty arrays", "{\"callers\":[]}\n--- exit 0 ---\n", true),
        ("blast outside line", "blast radius ...\n\nno indexed dependents outside the changed files themselves\n--- exit 0 ---\n", true),
        ("blast focus line", "no indexed dependents inside this session's focus (src)\n--- exit 0 ---\n", true),
        ("search focus line", "No results inside this session's focus (src). Pass scope: \"repo\" to search the whole repository.\n--- exit 0 ---\n", true),
        ("no callers, with a note", "No callers found for \"x\"\n\n> note\n--- exit 0 ---\n", true),
        ("rule 47 none, complete", "No callers found in the index for \"x\"\n\nComplete.\n--- exit 0 ---\n", true),
        ("rule 47 none, missing edges", "No callers found in the index for \"x\"\n\nMay be missing edges: 2 unresolved references named x\n--- exit 0 ---\n", true),
        ("rule 47 none, CLI glyph", "ℹ No callers found in the index for \"x\"\n\nComplete.\n--- exit 0 ---\n", true),
        ("rule 47 none, exit 1", "No callers found in the index for \"x\"\n\nComplete.\n--- exit 1 ---\n", false),
        ("sections, fork none", "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n", true),
        ("sections, rule 47 none", "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers found in the index)\n\n### src/b.rs:2\n- (no callers found in the index)\n\n> 7 references named \"run\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n> - src/b.rs:23\n\nComplete.\n--- exit 0 ---\n", true),
        ("sections, mixed none forms", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers found in the index)\n--- exit 0 ---\n", true),
        ("sections, one real entry", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- main (function) - src/main.rs:44\n--- exit 0 ---\n", false),
        ("sections, real entry first", concat!(
            "### src/a.rs:1\n- main (function) - src/main.rs:44\n\n",
            "### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n",
        ), false),
        ("one section, fork none", "### src/a.rs:1\n- (no callers)\n--- exit 0 ---\n", true),
        ("sections, no dash", "### src/a.rs:1\n  (no callers)\n\n### src/b.rs:2\n  (no callers)\n--- exit 0 ---\n", false),
        ("no callees", "No callees found for \"x\"\n--- exit 0 ---\n", true),
        ("blank", "\n--- exit 0 ---\n", true),
        ("unplaceable body", "unrecognised answer\n--- exit 0 ---\n", false),
        ("JSON listing an unreadable object", "[{\"x\":1}]\n--- exit 0 ---\n", false),
        ("no trailer", "No results found for \"x\"\n", false),
        ("non-zero exit", "--- exit 1 ---\n", false),
        ("stderr section, exit 1", "No results found for \"x\"\n--- stderr ---\nboom\n--- exit 1 ---\n", false),
    ] {
        let got = said_none(text);
        if got != want { failures.push(format!("{case}: got {got}, want {want}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

case_table! {
    zut_said_none,
}
