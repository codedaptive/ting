use crate::done::RuleOutcome;
use crate::done::completeness::{judge_completeness, read_done_answer};

const MCP_TEXT: &str = "call\tcallers/q.mcp-text\tcallers\t{}";
const CLI_JSON: &str = "cli\tcallers/q.cli-json\tcallers\tq\t-j";
const QUIET: &str = "cli\taffected/q.cli-quiet\taffected\tf\t-q";
const MCP_TEXT_OWNER: &str = "tools crates/tool-support/src/handlers/one_state_text_with_folder.rs:54";
const CLI_JSON_OWNER: &str = "server crates/cli-nav/src/nav_commands/graph/state_members.rs:17";
const QUIET_OWNER: &str = "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:110";

fn zut_judge_completeness() {
    for (case, row, text, failure, line, owner) in [
        ("text: after the entries, before Index", MCP_TEXT, "- main (function) - a.rs:4\n\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n", None, Some(3), MCP_TEXT_OWNER),
        ("text: reasons, then Stale and Index", MCP_TEXT, "- main (function) - a.rs:4\n\nMay be missing edges: 3 unresolved references named parse\nStale: a.rs\nIndex: abc write 1\n--- exit 0 ---\n", None, Some(3), MCP_TEXT_OWNER),
        ("text: a Checkpoint line after Index", MCP_TEXT, "- main (function) - a.rs:4\n\nComplete.\nIndex: abc write 1\n\nCheckpoint: head=abc fresh=yes\n--- exit 0 ---\n", None, Some(3), MCP_TEXT_OWNER),
        ("text: none", MCP_TEXT, "- main (function) - a.rs:4\nIndex: abc write 1\n--- exit 0 ---\n", Some("no completeness line"), None, MCP_TEXT_OWNER),
        ("text: two", MCP_TEXT, "Complete.\n- main (function) - a.rs:4\nComplete.\n--- exit 0 ---\n", Some("2 completeness lines"), Some(3), MCP_TEXT_OWNER),
        ("text: an Index line before it", MCP_TEXT, "- main (function) - a.rs:4\nIndex: abc write 1\nComplete.\n--- exit 0 ---\n", Some("`Index: abc write 1` before the completeness line"), Some(2), MCP_TEXT_OWNER),
        ("text: an entry after it", MCP_TEXT, "Complete.\n- main (function) - a.rs:4\n--- exit 0 ---\n", Some("`- main (function) - a.rs:4` after the completeness line"), Some(2), MCP_TEXT_OWNER),
        ("JSON: complete with no reasons", CLI_JSON, "{\"total\": 1, \"completeness\": {\"complete\": true, \"reasons\": []}}\n--- exit 0 ---\n", None, None, CLI_JSON_OWNER),
        ("JSON: reasons, not complete", CLI_JSON, "{\"completeness\": {\"complete\": false, \"reasons\": [{\"kind\": \"cut-short\", \"detail\": \"cut short by the limit of 20\"}]}}\n--- exit 0 ---\n", None, None, CLI_JSON_OWNER),
        ("JSON: complete with a reason", CLI_JSON, "{\"completeness\": {\"complete\": true, \"reasons\": [{\"kind\": \"cut-short\", \"detail\": \"cut short by depth 2\"}]}}\n--- exit 0 ---\n", Some("`complete` is true with 1 reasons"), None, CLI_JSON_OWNER),
        ("JSON: not complete with no reason", CLI_JSON, "{\"completeness\": {\"complete\": false, \"reasons\": []}}\n--- exit 0 ---\n", Some("`complete` is false with 0 reasons"), None, CLI_JSON_OWNER),
        ("JSON: no object", CLI_JSON, "{\"total\": 1}\n--- exit 0 ---\n", Some("no completeness object with a bool `complete`"), None, CLI_JSON_OWNER),
        ("JSON: no reasons list", CLI_JSON, "{\"completeness\": {\"complete\": true}}\n--- exit 0 ---\n", Some("completeness has no `reasons` list"), None, CLI_JSON_OWNER),
        ("JSON: a reason with no detail", CLI_JSON, "{\"completeness\": {\"complete\": false, \"reasons\": [{\"kind\": \"stale\"}]}}\n--- exit 0 ---\n", Some("a reason is not {kind, detail} strings: {\"kind\":\"stale\"}"), None, CLI_JSON_OWNER),
        ("quiet: entries on stdout, the line on stderr", QUIET, "a/t.swift\nb/t.swift\n--- stderr ---\nReached only through uncertain edges: b/t.swift\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n", None, Some(5), QUIET_OWNER),
        ("quiet: the line on stdout", QUIET, "a/t.swift\nComplete.\n--- stderr ---\nComplete.\n--- exit 0 ---\n", Some("--quiet stdout holds `Complete.`"), Some(2), QUIET_OWNER),
        ("quiet: an Index line on stdout", QUIET, "a/t.swift\nIndex: abc write 1\n--- stderr ---\nComplete.\n--- exit 0 ---\n", Some("--quiet stdout holds `Index: abc write 1`"), Some(2), QUIET_OWNER),
        ("quiet: none on stderr", QUIET, "a/t.swift\n--- exit 0 ---\n", Some("no completeness line"), None, QUIET_OWNER),
    ] {
        let verdict = judge_completeness(&read_done_answer(row, text).unwrap());
        let id = row.split('\t').nth(1).unwrap();
        let outcome = failure.map_or(RuleOutcome::Pass, |why| RuleOutcome::Fail(why.into()));
        assert_eq!(
            (verdict.rule, verdict.answer.as_str(), &verdict.outcome, verdict.line, verdict.owner.as_str()),
            (45, id, &outcome, line, owner),
            "{case}"
        );
    }
}

case_table! {
    zut_judge_completeness,
}
