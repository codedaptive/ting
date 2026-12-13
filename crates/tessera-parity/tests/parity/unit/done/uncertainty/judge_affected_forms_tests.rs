use crate::done::RuleOutcome;
use crate::done::uncertainty::judge_affected_forms;

/// Rule 49: affected's text marks an entry `[reached only through uncertain edges]`; its JSON lists the same entries
/// in `uncertainTests`, which is left out when none is marked.
fn zut_judge_affected_forms() {
    let text = |marked: &str| {
        format!(
            "Tests reached through the code graph, not tests shown to cover the change.\n\nAffected test files (2):\n\n  \
             t/a_test.swift\n  t/b_test.swift{marked}\n\nMay be missing edges: x\n--- exit 0 ---\n"
        )
    };
    let mark = " [reached only through uncertain edges]";
    let with = r#"{"affectedTests": ["t/a_test.swift", "t/b_test.swift"], "uncertainTests": ["t/b_test.swift"]}"#;
    let without = r#"{"affectedTests": ["t/a_test.swift", "t/b_test.swift"]}"#;
    for (case, text, json, want) in [
        ("the same test marked", text(mark), with, None),
        ("none marked, uncertainTests left out", text(""), without, None),
        ("listed but unmarked", text(""), with, Some("t/b_test.swift is in `uncertainTests`")),
        ("marked but not listed", text(mark), without, Some("t/b_test.swift is marked")),
        ("the JSON form is not JSON", text(""), "error", Some("not JSON")),
    ] {
        let verdict = judge_affected_forms("affected/q", &text, &format!("{json}\n--- exit 0 ---\n"));
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (50, "affected/q", None), "{case}");
        assert_eq!(verdict.owner, "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:128");
        match want {
            None => assert_eq!(verdict.outcome, RuleOutcome::Pass, "{case}"),
            Some(part) => assert!(matches!(&verdict.outcome, RuleOutcome::Fail(f) if f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}

case_table! {
    zut_judge_affected_forms,
}
