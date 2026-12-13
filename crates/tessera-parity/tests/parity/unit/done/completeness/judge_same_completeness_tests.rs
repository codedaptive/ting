use crate::done::RuleOutcome;
use crate::done::completeness::{judge_same_completeness, read_done_answer, DoneAnswer};

const CLI_TEXT_OWNER: &str = "server crates/cli-nav/src/nav_commands/graph/state_member_lines.rs:38";
const CLI_JSON_OWNER: &str = "server crates/cli-nav/src/nav_commands/graph/state_members.rs:17";

fn answer(route: &str, id: &str, body: &str) -> DoneAnswer {
    read_done_answer(&format!("{route}\t{id}\tcallers\tq"), &format!("{body}\n--- exit 0 ---\n")).unwrap()
}

fn object(details: &[&str]) -> String {
    let reasons: Vec<String> = details.iter().map(|d| format!("{{\"kind\": \"unresolved\", \"detail\": \"{d}\"}}")).collect();
    format!("{{\"completeness\": {{\"complete\": {}, \"reasons\": [{}]}}}}", details.is_empty(), reasons.join(", "))
}

fn zut_judge_same_completeness() {
    let parse = "3 unresolved references named parse";
    let run = "2 unresolved references named run";
    for (case, answers, expected) in [
        (
            "text: the same line",
            vec![answer("cli", "callers/q.cli-text", &format!("a\n\nMay be missing edges: {parse}")), answer("call", "callers/q.mcp-text", &format!("b\n\nMay be missing edges: {parse}"))],
            vec![("callers/q.cli-text", None, CLI_TEXT_OWNER)],
        ),
        (
            "text: another line",
            vec![answer("cli", "callers/q.cli-text", "a\n\nComplete."), answer("call", "callers/q.mcp-text", &format!("b\n\nMay be missing edges: {parse}"))],
            vec![("callers/q.cli-text", Some(format!("reasons [] where callers/q.mcp-text gives [{parse}]")), CLI_TEXT_OWNER)],
        ),
        (
            "JSON: the same object",
            vec![answer("call", "callers/q.mcp-json", &object(&[parse, run])), answer("cli", "callers/q.cli-json", &object(&[parse, run]))],
            vec![("callers/q.cli-json", None, CLI_JSON_OWNER)],
        ),
        (
            "JSON: reasons in another order",
            vec![answer("cli", "callers/q.cli-json", &object(&[run, parse])), answer("call", "callers/q.mcp-json", &object(&[parse, run]))],
            vec![("callers/q.cli-json", Some(format!("reasons [{run}; {parse}] where callers/q.mcp-json gives [{parse}; {run}]")), CLI_JSON_OWNER)],
        ),
        (
            "no MCP answer to pair, or one with no completeness",
            vec![answer("cli", "callers/q.cli-text", "a\n\nComplete."), answer("cli", "callers/r.cli-text", "a\n\nComplete."), answer("call", "callers/r.mcp-text", "b")],
            vec![],
        ),
    ] {
        let got: Vec<_> = judge_same_completeness(&answers)
            .into_iter()
            .map(|v| {
                assert_eq!((v.rule, v.line), (45, None), "{case}");
                (v.answer, v.outcome, v.owner)
            })
            .collect();
        let expected: Vec<_> = expected.into_iter().map(|(id, failure, owner)| (id.to_string(), failure.map_or(RuleOutcome::Pass, RuleOutcome::Fail), owner.to_string())).collect();
        assert_eq!(got, expected, "{case}");
    }
}

case_table! {
    zut_judge_same_completeness,
}
