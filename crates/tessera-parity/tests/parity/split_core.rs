//! Splits a comparison's differences into those the core-answer verdict judges and those it only reports.
use crate::answer_set::AnswerSet;
use crate::core_tool::core_tool;
use crate::core_verdict::CoreVerdict;
use crate::difference::Difference;
use crate::judge_core_answer::judge_core_answer;

/// The differences that stay failures (judged), and those reported with their reason, both in the order of
/// `diffs`. A difference in an answer that is not core (core_tool) is reported as `not a core answer`; a core
/// answer whose texts differ but whose entries are the same (judge_core_answer) is reported as `same <core>
/// entries`. Every other core difference is judged: different entries, no entries where an answer did not say
/// none, or an answer one side lacks.
pub fn split_core(diffs: Vec<Difference>, left: &AnswerSet, right: &AnswerSet)
    -> (Vec<Difference>, Vec<(Difference, String)>) {
    let mut judged = Vec::new();
    let mut reported = Vec::new();
    for diff in diffs {
        match (core_tool(diff.key()), &diff) {
            (None, _) => reported.push((diff, "not a core answer".to_string())),
            (Some(core), Difference::Differs { key, .. })
                if judge_core_answer(&left[key], &right[key]) == CoreVerdict::Same =>
            {
                reported.push((diff, format!("same {core} entries")));
            }
            _ => judged.push(diff),
        }
    }
    (judged, reported)
}
