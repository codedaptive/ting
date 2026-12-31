//! Every Done 13 verdict on a set of answers.
use super::{
    judge_affected_basis, judge_completeness, judge_empty_answer, judge_reasons, judge_same_completeness, DoneAnswer,
};
use crate::done::RuleVerdict;

/// Each answer's verdicts in the given order, rules 45, 46, 47 and 48 as they apply to it, then rule 45's verdicts on
/// each CLI answer paired with the MCP answer to the same query.
pub fn judge_done_13(answers: &[DoneAnswer]) -> Vec<RuleVerdict> {
    let mut verdicts = Vec::new();
    for answer in answers {
        verdicts.push(judge_completeness(answer));
        verdicts.extend(judge_reasons(answer));
        verdicts.extend(judge_empty_answer(answer));
        verdicts.extend(judge_affected_basis(answer));
    }
    verdicts.extend(judge_same_completeness(answers));
    verdicts
}
