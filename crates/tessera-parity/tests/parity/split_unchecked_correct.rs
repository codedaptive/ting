//! Set aside the correct answers a run could not check because it skipped their query.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;

/// Splits `entries` into the facts to check and the facts the run could not check. Entries sharing an `id` are
/// forms of one fact, in entry order (the JSON form first, then the `mcp-text` form). Per id, the first form whose
/// `answer` the run's skip list does not name is checked, and only that one; its later forms are dropped. An id
/// whose forms are all skipped is unchecked once: its first form with that form's skip reason. Both lists follow
/// the order of each id's first appearance. A skipped query has no answer to check, which is not the same as an
/// answer that lacks the fact.
pub fn split_unchecked_correct(
    entries: Vec<CorrectAnswer>,
    skipped: &BTreeMap<AnswerKey, String>,
) -> (Vec<CorrectAnswer>, Vec<(CorrectAnswer, String)>) {
    // One slot per id, in first-appearance order: Ok once a form is checkable, else the first skipped form.
    let mut slots: Vec<Result<CorrectAnswer, (CorrectAnswer, String)>> = Vec::new();
    let mut slot_of: BTreeMap<String, usize> = BTreeMap::new();
    for entry in entries {
        let id = entry.id.clone();
        let form = match skipped.get(&entry.answer) {
            Some(reason) => Err((entry, reason.clone())),
            None => Ok(entry),
        };
        match slot_of.get(&id) {
            Some(&i) if slots[i].is_err() && form.is_ok() => slots[i] = form,
            Some(_) => {}
            None => {
                slot_of.insert(id, slots.len());
                slots.push(form);
            }
        }
    }
    let mut checked = Vec::new();
    let mut unchecked = Vec::new();
    for slot in slots {
        match slot {
            Ok(entry) => checked.push(entry),
            Err(pair) => unchecked.push(pair),
        }
    }
    (checked, unchecked)
}
