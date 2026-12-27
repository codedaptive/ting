// codechi:test zut
use crate::done::RuleOutcome;
use crate::done::completeness::{judge_empty_answer, read_done_answer};

const CALLERS_MCP: &str = "call\tcallers/absent.mcp-text\tcallers\t{}";
const CALLERS_CLI: &str = "cli\tcallers/absent.cli-text\tcallers\tq";
const AFFECTED: &str = "cli\taffected/absent.cli-text\taffected\tf";
const ORPHANS: &str = "query\torphans/base\torphans\t-b\tx";
const IMPACT_MCP: &str = "call\timpact/absent.mcp-text\timpact\t{}";
const CALLERS_MCP_OWNER: &str = "tools crates/tool-support/src/handlers/symbols/single_definition_listing.rs:33";
const SECTIONED_MCP_OWNER: &str = "tools crates/tool-support/src/handlers/symbols/neighbour_sections.rs:46";
const ABSENT_MCP_OWNER: &str = "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:39";
const IMPACT_MCP_OWNER: &str = "tools crates/tool-nav/src/handlers/impact/impact_parts.rs:27";
const CALLERS_CLI_OWNER: &str = "server crates/cli-nav/src/nav_commands/graph/not_found_line.rs:16";
const AFFECTED_OWNER: &str = "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:104";
const ORPHANS_OWNER: &str = "tools crates/tool-orphans/src/render/text_report.rs:18";

#[test]
fn zut_judge_empty_answer() {
    let orphans_end = "excluded: test 0, implementation 0, constructor 0, entry 0\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n";
    let mut failed = Vec::new();
    for (case, row, text, expected) in [
        ("rule 47's example", CALLERS_MCP, "No callers found in the index for \"parse\"\n\nMay be missing edges: 3 unresolved references named parse\n--- exit 0 ---\n".to_string(), Some((None, Some(1), CALLERS_MCP_OWNER))),
        ("sectioned: a definition with no callers found", CALLERS_MCP, "**Callers of parse — 2 distinct definitions (narrow with `file`)**\n\n**parse** (function) — a.rs:1\n- (no callers found in the index)\n\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n".to_string(), Some((None, Some(4), SECTIONED_MCP_OWNER))),
        ("no symbol found in the index", CALLERS_MCP, "No symbol \"zz\" found in the index\n\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n".to_string(), Some((None, Some(1), ABSENT_MCP_OWNER))),
        ("impact: no symbol found in the index", IMPACT_MCP, "No symbol \"zz\" found in the index\n\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n".to_string(), Some((None, Some(1), IMPACT_MCP_OWNER))),
        ("not found in the codebase", CALLERS_MCP, "Symbol \"zz\" not found in the codebase\n\nComplete.\nIndex: abc write 1\n--- exit 0 ---\n".to_string(), Some((Some("`Symbol  not found in the codebase` says what exists"), Some(1), ABSENT_MCP_OWNER))),
        ("does not exist", CALLERS_MCP, "parse does not exist\nNo callers found in the index for \"parse\"\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`parse does not exist` says what exists"), Some(1), ABSENT_MCP_OWNER))),
        ("no thing exists", CALLERS_MCP, "No symbols exist named parse\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`No symbols exist named parse` says what exists"), Some(1), ABSENT_MCP_OWNER))),
        ("not found, the index not named", CALLERS_CLI, "ℹ Symbol \"zz\" not found\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("no line says what was searched"), None, CALLERS_CLI_OWNER))),
        ("a quoted name is no claim", CALLERS_CLI, "ℹ No callers found in the index for \"unusedFoo\" — did you mean: deadBar, dead?\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(1), CALLERS_CLI_OWNER))),
        ("a name inside a word is no claim", CALLERS_CLI, "No callers found in the index for unusedFoo\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(1), CALLERS_CLI_OWNER))),
        ("has no callers", CALLERS_MCP, "parse has no callers\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`parse has no callers` says what exists"), Some(1), CALLERS_MCP_OWNER))),
        ("unused", CALLERS_MCP, "No callers found: parse is unused\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`No callers found: parse is unused` says what exists"), Some(1), CALLERS_MCP_OWNER))),
        ("dead", CALLERS_CLI, "Dead code: parse\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`Dead code: parse` says what exists"), Some(1), CALLERS_CLI_OWNER))),
        ("affected search says what was searched", AFFECTED, "No test files reached through the code graph from the changed files.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(1), AFFECTED_OWNER))),
        ("affected existence claim", AFFECTED, "No test files exist in the index.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("`No test files exist in the index.` says what exists"), Some(1), AFFECTED_OWNER))),
        ("says no tests are affected, not what was searched", AFFECTED, "Tests reached through the code graph, not tests shown to cover the change.\nℹ No test files affected by the changed files.\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("no line says what was searched"), None, AFFECTED_OWNER))),
        ("the completeness line first", CALLERS_MCP, "Complete.\nNo callers found in the index for \"parse\"\n--- exit 0 ---\n".to_string(), Some((Some("the completeness line comes before what was searched"), Some(2), CALLERS_MCP_OWNER))),
        ("orphans: its heading, an indented entry named deadCode", ORPHANS, format!("orphans — x...HEAD (merge base abc)\n\nsymbols with no callers found (1)\n  a.rs:1-2  function  deadCode\n{orphans_end}"), Some((None, Some(3), ORPHANS_OWNER))),
        ("orphans: called orphaned", ORPHANS, format!("orphans — x...HEAD (merge base abc)\n\norphaned symbols (0)\n{orphans_end}"), Some((Some("`orphaned symbols (0)` says what exists"), Some(3), ORPHANS_OWNER))),
        ("orphans: no heading", ORPHANS, format!("orphans — x...HEAD (merge base abc)\n\n{orphans_end}"), Some((Some("no line says what was searched"), None, ORPHANS_OWNER))),
        ("an answer with entries is not judged", "call\tcallers/q.mcp-text\tcallers\t{}", "- main (function) - a.rs:4\n\nComplete.\n--- exit 0 ---\n".to_string(), None),
        ("a JSON answer is not judged", "call\tcallers/absent.mcp-json\tcallers\t{}", "{\"message\": \"parse has no callers\"}\n--- exit 0 ---\n".to_string(), None),
    ] {
        if std::panic::catch_unwind(|| {
            let answer = read_done_answer(row, &text).unwrap();
            let id = row.split('\t').nth(1).unwrap();
            let got = judge_empty_answer(&answer).map(|v| {
                assert_eq!((v.rule, v.answer.as_str()), (47, id), "{case}");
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
