use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_impact_forms, AnswerKind};

/// Rule 49: in impact's text an entry reached only through marked edges reads
/// `name:line [reached only through uncertain edges]`; in its JSON it carries `"uncertainPath": true`.
fn zut_judge_impact_forms() {
    let json = r#"{"affected": [
        {"name": "save", "startLine": 117, "uncertainPath": false},
        {"name": "reenroll", "startLine": 648, "uncertainPath": true},
        {"name": "body", "startLine": 0, "uncertainPath": true}]}
--- exit 0 ---
"#;
    let mcp = "**a.swift:**\nsave:117, reenroll:648 [reached only through uncertain edges]\n";
    let cli = "a.swift\n  method      save:117\n  method      reenroll:648 [reached only through uncertain edges]\n  \
        property    body [reached only through uncertain edges]\n";
    for (case, kind, text, json, want) in [
        ("MCP text agrees; body is not shown", AnswerKind::ImpactMcpText, mcp, json, None),
        ("CLI text agrees, body at line 0 shown without its line", AnswerKind::ImpactCliText, cli, json, None),
        ("an unmarked uncertain entry", AnswerKind::ImpactMcpText, "save:117, reenroll:648\n", json, Some("reenroll:648 has")),
        (
            "a marked certain entry",
            AnswerKind::ImpactMcpText,
            "save:117 [reached only through uncertain edges]\n",
            json,
            Some("save:117 is marked"),
        ),
        (
            "one name and line shown both ways is not compared",
            AnswerKind::ImpactMcpText,
            "save:117, reenroll:648\nreenroll:648 [reached only through uncertain edges]\n",
            json,
            None,
        ),
        ("the JSON form is not JSON", AnswerKind::ImpactMcpText, mcp, "No impact\n", Some("not JSON")),
    ] {
        let verdict = judge_impact_forms("impact/q", kind, text, json);
        assert_eq!((verdict.rule, verdict.answer.as_str()), (50, "impact/q"), "{case}");
        let owner = match kind {
            AnswerKind::ImpactCliText => "server crates/cli-nav/src/nav_commands/graph/print_impact_text.rs:66",
            _ => "tools crates/tool-nav/src/handlers/impact/format_focused_impact.rs:48",
        };
        assert_eq!(verdict.owner, owner, "{case}");
        match want {
            None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
            Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}

case_table! {
    zut_judge_impact_forms,
}
