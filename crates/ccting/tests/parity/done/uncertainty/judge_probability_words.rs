//! Rule 51 on an answer: it never calls the confidence number a probability.
use super::{answer_owner, probability_claim, AnswerKind};
use crate::done::{RuleOutcome, RuleVerdict};

/// One rule 51 verdict on answer `id` of `kind` (SPEC-ting-server rule 51): no line of its own words speaks of a
/// probability except to say the number is not one (probability_claim).
pub fn judge_probability_words(id: &str, kind: AnswerKind, text: &str) -> RuleVerdict {
    let line = probability_claim(text);
    RuleVerdict {
        rule: 51,
        answer: id.to_string(),
        line,
        outcome: line.map_or(RuleOutcome::Pass, |_| RuleOutcome::Fail("the answer calls something a probability".into())),
        owner: answer_owner(kind).to_string(),
    }
}
