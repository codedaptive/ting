use crate::done::RuleOutcome;
use crate::done::completeness::{judge_done_13, read_done_answer};

fn zut_judge_done_13() {
    let basis = "Tests reached through the code graph, not tests shown to cover the change.";
    let answers = [
        read_done_answer("cli\taffected/absent.cli-text\taffected\tf", &format!("{basis}\nNo tests found in the index\n\nComplete.\n--- exit 0 ---\n")).unwrap(),
        read_done_answer("cli\tcallers/q.cli-text\tcallers\tq", "a\n--- exit 0 ---\n").unwrap(),
        read_done_answer("call\tcallers/q.mcp-text\tcallers\t{}", "b\n\nComplete.\n--- exit 0 ---\n").unwrap(),
    ];
    let got: Vec<_> = judge_done_13(&answers)
        .into_iter()
        .map(|v| (v.rule, v.answer, v.outcome == RuleOutcome::Pass))
        .collect();
    let expected = [
        (45, "affected/absent.cli-text", true),
        (46, "affected/absent.cli-text", true),
        (47, "affected/absent.cli-text", true),
        (48, "affected/absent.cli-text", true),
        (45, "callers/q.cli-text", false),
        (45, "callers/q.mcp-text", true),
        (46, "callers/q.mcp-text", true),
    ];
    assert_eq!(got, expected.map(|(rule, id, pass)| (rule, id.to_string(), pass)));
}

case_table! {
    zut_judge_done_13,
}
