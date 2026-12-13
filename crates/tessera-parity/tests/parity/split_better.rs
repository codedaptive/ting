//! Splits judged differences into failures and those where Tessera's answer is the better one (ADR 0029).
use crate::answer_set::AnswerSet;
use crate::check_correct_answers::check_correct_answers;
use crate::correct_answer::CorrectAnswer;
use crate::difference::Difference;

/// The differences that stay judged, and those moved to better with the reason `better: correct <id>`, both in the
/// order of `diffs`. A difference is better only when a correctness fact for its answer (`fact.answer` is the
/// difference's key) is shown by `right` (Tessera's set) and not by `left` (the fork's), as check_correct_answers
/// reads them. No fact, or a fact both or neither side shows, leaves it judged: a difference passes on a checked
/// fact, never on Tessera's word.
pub fn split_better(diffs: Vec<(Difference, Option<&'static str>)>, facts: &[CorrectAnswer],
    left: &AnswerSet, right: &AnswerSet)
    -> (Vec<(Difference, Option<&'static str>)>, Vec<(Difference, String)>) {
    let shows = |fact: &CorrectAnswer, set: &AnswerSet| check_correct_answers(std::slice::from_ref(fact), set).is_empty();
    let mut judged = Vec::new();
    let mut better = Vec::new();
    for (diff, tag) in diffs {
        let fact = facts.iter().find(|f| &f.answer == diff.key() && shows(f, right) && !shows(f, left));
        match fact {
            Some(fact) => better.push((diff, format!("better: correct {}", fact.id))),
            None => judged.push((diff, tag)),
        }
    }
    (judged, better)
}
