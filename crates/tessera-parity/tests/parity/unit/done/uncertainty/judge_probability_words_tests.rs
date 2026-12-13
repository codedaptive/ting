use crate::done::RuleOutcome;
use crate::done::uncertainty::{judge_probability_words, AnswerKind};

/// Rule 51: no answer calls the number a probability.
fn zut_judge_probability_words() {
    for (case, kind, text, want) in [
        ("marks only", AnswerKind::ExploreText, "- a → b [low confidence 0.7]\n", (None, None)),
        (
            "a claim",
            AnswerKind::ImpactMcpText,
            "**Impact**\nsave:117 (probability 0.7)\n",
            (Some(2), Some("tools crates/tool-nav/src/handlers/impact/format_focused_impact.rs:48")),
        ),
    ] {
        let verdict = judge_probability_words("t/q", kind, text);
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (51, "t/q", want.0), "{case}");
        assert_eq!(matches!(verdict.outcome, RuleOutcome::Fail(_)), want.1.is_some(), "{case}");
        if let Some(owner) = want.1 {
            assert_eq!(verdict.owner, owner, "{case}");
        }
    }
}

case_table! {
    zut_judge_probability_words,
}
