// codechi:test zut
use crate::done::RuleOutcome;
use crate::done::completeness::{judge_reasons, read_done_answer};

const MCP_TEXT: &str = "call\timpact/q.mcp-text\timpact\t{}";
const CUT_MCP: &str = "call\tcallers/cut-short.mcp-text\tcallers\t{}";
const CALLERS_MCP: &str = "call\tcallers/q.mcp-text\tcallers\t{}";
const CALLEES_MCP: &str = "call\tcallees/q.mcp-text\tcallees\t{}";
const CALLERS_CLI: &str = "cli\tcallers/q.cli-text\tcallers\tq";
const CALLEES_CLI: &str = "cli\tcallees/q.cli-text\tcallees\tq";
const CLI_JSON: &str = "cli\tcallers/q.cli-json\tcallers\tq\t-j";
const CALLEES_CLI_JSON: &str = "cli\tcallees/q.cli-json\tcallees\tq\t-j";
const MCP_JSON: &str = "call\tcallers/q.mcp-json\tcallers\t{}";
const WORDS: &str = "tools crates/tool-support/src/completeness/reason_details.rs:7";
const KIND: &str = "tools crates/tool-support/src/completeness/completeness_json.rs:10";
const DEF_CUT: &str = "tools crates/tool-support/src/handlers/symbols/neighbour_cut_line.rs:10";
const MOST_CUT: &str = "tools crates/tool-support/src/handlers/symbols/limit_hint.rs:5";
const LIST_CUT: &str = "tools crates/tool-support/src/handlers/symbols/neighbour_sections.rs:57";
const OUTSIDE_CUT: &str = "tools crates/tool-support/src/handlers/symbols/outside_focus_lines.rs:22";
const CLI_CUT: &str = "server crates/cli-nav/src/nav_commands/graph/print_graph_text.rs:144";
const CLI_MORE_CUT: &str = "server crates/cli-nav/src/nav_commands/graph/print_graph_text.rs";

fn json(complete: bool, reasons: &str, truncated: bool) -> String {
    format!("{{\"truncated\": {truncated}, \"completeness\": {{\"complete\": {complete}, \"reasons\": [{reasons}]}}}}\n--- exit 0 ---\n")
}

#[test]
fn zut_judge_reasons() {
    let unresolved = r#"{"kind": "unresolved", "detail": "3 unresolved references named parse"}"#;
    let cut = r#"{"kind": "cut-short", "detail": "cut short by the limit of 5"}"#;
    let mut failed = Vec::new();
    for (case, row, text, expected) in [
        ("text: rule 45's example and a limit", MCP_TEXT, "a\n\nMay be missing edges: 3 unresolved references named parse; cut short by depth 2\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: complete", MCP_TEXT, "a\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: words of no reason", MCP_TEXT, "May be missing edges: some callers may hide\n--- exit 0 ---\n".to_string(), Some((Some("`some callers may hide` is no rule 46 reason with what it applies to"), Some(1), WORDS))),
        ("text: not-indexed with no count", MCP_TEXT, "May be missing edges: files not in the index\n--- exit 0 ---\n".to_string(), Some((Some("`files not in the index` is no rule 46 reason with what it applies to"), Some(1), WORDS))),
        ("text: no completeness, not cut", MCP_TEXT, "a\n--- exit 0 ---\n".to_string(), None),
        ("text: the cut-short form names its limit", CUT_MCP, "a\n\nMay be missing edges: cut short by the limit of 1\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: a cut-short id with no cut line and no reason", CUT_MCP, "a\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: the MCP list's cut line, no reason", CALLERS_MCP, "- main (function) - a.rs:4\n- … +3 more; pass limit: 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(2), LIST_CUT))),
        ("text: the MCP list's cut line, its reason", CALLERS_MCP, "- main (function) - a.rs:4\n- … +3 more; pass limit: 4 to show all.\n\nMay be missing edges: cut short by the limit of 1\n--- exit 0 ---\n".to_string(), Some((None, Some(4), WORDS))),
        ("text: the outside-focus list's cut line, no reason", CALLERS_MCP, "- a (function) - src/a.rs:2\n\n## Outside focus (2)\n\n- c (function) - srcx/c.rs:4 — via import\n- … +1 more; pass limit: 2 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(6), OUTSIDE_CUT))),
        ("text: a later definition's list cut belongs to the in-focus list", CALLERS_MCP, "## Outside focus (1)\n\n- c (function) - srcx/c.rs:4\n\n**Callers of parse**\n- main (function) - a.rs:4\n- … +3 more; pass limit: 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(7), LIST_CUT))),
        ("text: the MCP list's over-100 cut line, no reason", CALLERS_MCP, "- main (function) - a.rs:4\n- … +249 more; pass limit: 100 for the most (the CLI --limit 250 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(2), LIST_CUT))),
        ("text: the MCP list's cut line at 100, no reason", CALLERS_MCP, "- main (function) - a.rs:4\n- … +99 more; pass limit: 100 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(2), LIST_CUT))),
        ("text: bound pin, a +N more line asking limit 250 is no cut line", CALLERS_MCP, "- main (function) - a.rs:4\n- … +249 more; pass limit: 250 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(4), WORDS))),
        ("text: the MCP definition's over-100 cut line at 101, no reason", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 100 of 101 callers; pass limit: 100 for the most (the CLI --limit 101 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), MOST_CUT))),
        ("text: the MCP definition's cut line at 50, no reason", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 50 callers; pass limit: 50 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), DEF_CUT))),
        ("text: bound pin, a for-the-most line asking CLI limit 50 is no cut line", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 50 callers; pass limit: 100 for the most (the CLI --limit 50 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: bound pin, a +N more line asking limit 101 is no cut line", CALLERS_MCP, "- main (function) - a.rs:4\n- … +249 more; pass limit: 101 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(4), WORDS))),
        ("text: bound pin, a for-the-most line asking CLI limit 100 is no cut line", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 100 callers; pass limit: 100 for the most (the CLI --limit 100 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: bound pin, a +N more line asking CLI limit 100 for the most is no cut line", CALLERS_MCP, "- main (function) - a.rs:4\n- … +249 more; pass limit: 100 for the most (the CLI --limit 100 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(4), WORDS))),
        ("text: bound pin, a definition line asking limit 101 is no cut line", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 101 callers; pass limit: 101 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: the old MCP list line is no cut line", CALLERS_MCP, "- main (function) - a.rs:4\n- … +3 more (pass `limit` to widen)\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(4), WORDS))),
        ("text: the MCP definition's cut line, no reason", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 4 callers; pass limit: 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), DEF_CUT))),
        ("text: a fractional shown count is no cut line", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1.5 of 4 callers; pass limit: 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: the MCP definition's cut line, its reason", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 4 callers; pass limit: 4 to show all.\n\nMay be missing edges: cut short by the limit of 1\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: the MCP definition's over-100 cut line, no reason", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 100 of 250 callers; pass limit: 100 for the most (the CLI --limit 250 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), MOST_CUT))),
        ("text: the MCP definition's callees cut line, no reason", CALLEES_MCP, "**Callees of parse**\n- lex (function) - a.rs:9\n\n> Showing 1 of 4 callees; pass limit: 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), DEF_CUT))),
        ("text: the MCP definition's over-100 callees cut line, no reason", CALLEES_MCP, "**Callees of parse**\n- lex (function) - a.rs:9\n\n> Showing 100 of 250 callees; pass limit: 100 for the most (the CLI --limit 250 shows all).\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(4), MOST_CUT))),
        ("text: the old MCP callees line is no cut line", CALLEES_MCP, "**Callees of parse**\n- lex (function) - a.rs:9\n\n> Showing 1 of 4 callees; pass `limit` (up to 100) to widen.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: the old callers line is no cut line", CALLERS_MCP, "**Callers of parse**\n- main (function) - a.rs:4\n\n> Showing 1 of 4 callers; pass `limit` (up to 100) to widen.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(6), WORDS))),
        ("text: the CLI's dim cut line, no reason", CALLERS_CLI, "Callers of parse:\n  main\n\x1b[2mShowing 1 of 4 callers; pass --limit 4 to show all.\x1b[0m\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(3), CLI_CUT))),
        ("text: the CLI's cut line, its reason", CALLERS_CLI, "Callers of parse:\n  main\nShowing 1 of 4 callers; pass --limit 4 to show all.\n\nMay be missing edges: cut short by the limit of 1\n--- exit 0 ---\n".to_string(), Some((None, Some(5), WORDS))),
        ("text: the CLI's callees cut line, no reason", CALLEES_CLI, "Callees of parse:\n  lex\nShowing 1 of 4 callees; pass --limit 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(3), CLI_CUT))),
        ("text: the CLI multi-definition list's cut line, no reason", CALLERS_CLI, "Callers of \"parse\" — 2 distinct definitions (narrow with --file):\n  main\n- … +3 more; pass --limit 4 to show all.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(3), CLI_MORE_CUT))),
        ("text: the old CLI line is no cut line", CALLERS_CLI, "Callers of parse:\n  main\nShowing 1 of 4; pass --limit 4 to widen.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(5), WORDS))),
        ("JSON: kinds match their words", CLI_JSON, json(false, &format!("{unresolved}, {cut}"), true), Some((None, None, WORDS))),
        ("JSON: a kind outside the list", CLI_JSON, json(false, r#"{"kind": "missing", "detail": "3 unresolved references named parse"}"#, false), Some((Some("reason missing: `3 unresolved references named parse` is not its kind's words"), None, KIND))),
        ("JSON: a kind with another kind's words", CLI_JSON, json(false, r#"{"kind": "stale", "detail": "3 unresolved references named parse"}"#, false), Some((Some("reason stale: `3 unresolved references named parse` is not its kind's words"), None, KIND))),
        ("JSON: truncated with no cut-short", CLI_JSON, json(true, "", true), Some((Some("cut short, but no cut-short reason"), None, "server crates/cli-nav/src/nav_commands/graph/graph_json.rs:94"))),
        ("JSON: CLI callees truncated with no cut-short", CALLEES_CLI_JSON, json(true, "", true), Some((Some("cut short, but no cut-short reason"), None, "server crates/cli-nav/src/nav_commands/graph/graph_json.rs:94"))),
        ("JSON: MCP callers truncated with no cut-short", MCP_JSON, json(true, "", true), Some((Some("cut short, but no cut-short reason"), None, "tools crates/tool-nav/src/handlers/callers/callers_json.rs:86"))),
        ("JSON: not truncated, complete", CLI_JSON, json(true, "", false), Some((None, None, WORDS))),
    ] {
        if std::panic::catch_unwind(|| {
            let answer = read_done_answer(row, &text).unwrap();
            let id = row.split('\t').nth(1).unwrap();
            let got = judge_reasons(&answer).map(|v| {
                assert_eq!((v.rule, v.answer.as_str()), (46, id), "{case}");
                (v.outcome, v.line, v.owner)
            });
            let expected = expected.map(|(failure, line, owner)| (failure.map_or(RuleOutcome::Pass, |why| RuleOutcome::Fail(why.into())), line, owner.to_string()));
            assert_eq!(got, expected, "{case}");
        }).is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
