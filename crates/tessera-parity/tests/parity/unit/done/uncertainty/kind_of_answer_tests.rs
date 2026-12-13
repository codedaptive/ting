use crate::done::uncertainty::{kind_of_answer, AnswerKind};

fn zut_kind_of_answer() {
    let json = "{\n  \"a\": 1\n}\n--- exit 0 ---\n";
    let text = "**Impact: \"x\" affects 1 symbols**\n--- exit 0 ---\n";
    for (case, id, answer, want) in [
        ("explore", "explore/q", text, Some(AnswerKind::ExploreText)),
        ("cli explore", "cli-explore/q", text, Some(AnswerKind::ExploreText)),
        ("impact text over MCP", "impact/q", text, Some(AnswerKind::ImpactMcpText)),
        ("impact -j through the query route", "impact/q-json", json, Some(AnswerKind::ImpactJson)),
        ("impact CLI text", "cli-impact/q", text, Some(AnswerKind::ImpactCliText)),
        ("impact CLI JSON", "cli-impact/q-json", json, Some(AnswerKind::ImpactJson)),
        ("affected text", "affected/q", text, Some(AnswerKind::AffectedText)),
        ("affected JSON", "affected/q-json", json, Some(AnswerKind::AffectedJson)),
        ("suspects", "suspects/all", json, Some(AnswerKind::Suspects)),
        ("help", "help/impact", text, Some(AnswerKind::Help)),
        ("another tool", "callers/q", text, None),
        ("no tool part", "q", text, None),
    ] {
        assert_eq!(kind_of_answer(id, answer), want, "{case}");
    }
}

case_table! {
    zut_kind_of_answer,
}
