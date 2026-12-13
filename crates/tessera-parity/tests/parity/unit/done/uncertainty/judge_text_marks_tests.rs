use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_text_marks, AnswerKind};

const RELATIONSHIPS: &str = "tools crates/tool-explore/src/handlers/explore/build_explore_relationships.rs:19";
const FLOW: &str = "tools crates/tool-explore/src/handlers/explore/flow/build_flow_narrative.rs:86";
const MCP_IMPACT: &str = "tools crates/tool-nav/src/handlers/impact/format_focused_impact.rs:48";
const AFFECTED: &str = "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:128";

/// Rule 49's text marks: on edge lines `[name only]` then `[low confidence <n>]`; on entries
/// `[reached only through uncertain edges]` after the entry.
fn zut_judge_text_marks() {
    let explore = "**Relationships**\n\n**calls:**\n- a → b [name only] [low confidence 0.7]\n\
        - c → d [low confidence 0.7] [name only]\n- e → f [low confidence x]\n\n\
        **Flow (call path among the symbols you queried)**\n1. a (a.rs:1)\n   ↓ calls [name only]\n2. b (b.rs:2)\n";
    let impact = "**a.rs:**\nrun:3 [reached only through uncertain edges], save:9\n\
        load:4 [reached only through uncertain edges]x\n--- exit 0 ---\n";
    let affected = "Tests reached through the code graph, not tests shown to cover the change.\n\n\
        Affected test files (1):\n\n  t/a_test.rs [reached only through uncertain edges]\n";
    let cli_impact = "src/a.rs\n  method      run:3 [name only]\n";
    for (case, kind, text, want) in [
        (
            "explore: the out-of-order and non-numeric marks fail; the flow arrow passes",
            AnswerKind::ExploreText,
            explore,
            vec![
                (Some(5), true, RELATIONSHIPS, Some("(and 1 more lines)")),
                (None, false, FLOW, None),
            ],
        ),
        ("explore with no edge lines: no verdict", AnswerKind::ExploreText, "**Exploration: q**\n", vec![]),
        ("impact: a mark not ending its entry", AnswerKind::ImpactMcpText, impact, vec![(Some(3), true, MCP_IMPACT, None)]),
        ("affected: a well-formed mark", AnswerKind::AffectedText, affected, vec![(None, false, AFFECTED, None)]),
        (
            "impact CLI: an edge mark on an entry line",
            AnswerKind::ImpactCliText,
            cli_impact,
            vec![(Some(2), true, "server crates/cli-nav/src/nav_commands/graph/print_impact_text.rs:66", None)],
        ),
        ("JSON is not judged here", AnswerKind::ImpactJson, "{}", vec![]),
    ] {
        let verdicts = judge_text_marks("t/q", kind, text);
        assert_eq!(verdicts.len(), want.len(), "{case}: {verdicts:?}");
        for (verdict, (line, fails, owner, more)) in verdicts.iter().zip(want) {
            assert_eq!((verdict.rule, verdict.answer.as_str()), (49, "t/q"), "{case}");
            assert_eq!((verdict.line, matches!(verdict.outcome, RuleOutcome::Fail(_)), verdict.owner.as_str()), (line, fails, owner), "{case}");
            if let Some(more) = more {
                assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.ends_with(more)), "{case}: {verdict:?}");
            }
        }
    }
}

case_table! {
    zut_judge_text_marks,
}
