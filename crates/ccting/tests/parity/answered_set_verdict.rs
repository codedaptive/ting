//! The verdict on an answered language's set: its correct answers checked, then its comparison counted.
use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::answered_verdict::answered_verdict;
use crate::check_correct_answers::check_correct_answers;
use crate::correct_answer::CorrectAnswer;
use crate::lang_outcome::LangOutcome;
use crate::split_unchecked_correct::split_unchecked_correct;

/// Judges `set` for `lang`. With `correct` (the language's correct entries and the run's skip list), each fact
/// the run could not check is printed as NOT CHECKED and each failed correct answer is printed and counted as a
/// problem. Then `compare` adds its differences, and its error is returned as is. Any unchecked fact fails the
/// language with "correctness not checked" (until a language's correct rows are all checked, the language
/// is failed), alongside the problem count when there are problems.
pub fn answered_set_verdict(
    lang: &str,
    correct: Option<(Vec<CorrectAnswer>, BTreeMap<AnswerKey, String>)>,
    set: &AnswerSet,
    compare: impl FnOnce() -> Result<usize, String>,
) -> Result<LangOutcome, String> {
    let mut problems = 0;
    let mut unchecked_facts = 0;
    if let Some((entries, skipped)) = correct {
        let (entries, unchecked) = split_unchecked_correct(entries, &skipped);
        for (entry, reason) in &unchecked {
            println!("  {lang}: correct {} NOT CHECKED: {} skipped ({reason})", entry.id, entry.answer);
        }
        unchecked_facts = unchecked.len();
        for failure in check_correct_answers(&entries, set) {
            println!("  {lang}: {failure}");
            problems += 1;
        }
    }
    problems += compare()?;
    Ok(answered_verdict(problems, unchecked_facts))
}
