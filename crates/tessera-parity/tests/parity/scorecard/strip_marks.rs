//! Takes the rule-49 marks off one line of a text answer.

use crate::uncertain_mark::UNCERTAIN_MARK;

const NAME_ONLY: &str = "[name only]";
const LOW_CONFIDENCE: &str = "[low confidence ";

/// `line` without its server spec rule-49 marks (`[name only]`, `[low confidence <n>]`,
/// `[reached only through uncertain edges]`), each removed with the one space before it when there is one; with
/// `n` of the low-confidence mark (None when there is none) and whether a name-only mark was there. A line with
/// no mark comes back unchanged with (None, false).
pub fn strip_marks(line: &str) -> (String, Option<f64>, bool) {
    let mut out = line.to_string();
    let name_only = remove_all(&mut out, NAME_ONLY);
    remove_all(&mut out, UNCERTAIN_MARK);
    let confidence = remove_low_confidence(&mut out);
    (out, confidence, name_only)
}

/// Removes every `mark`; true when there was one.
fn remove_all(line: &mut String, mark: &str) -> bool {
    let mut found = false;
    while let Some(at) = line.find(mark) {
        cut(line, at, at + mark.len());
        found = true;
    }
    found
}

/// Removes every `[low confidence <n>]` whose `n` is a number; the last such `n`.
fn remove_low_confidence(line: &mut String) -> Option<f64> {
    let mut confidence = None;
    let mut from = 0;
    while let Some(at) = line[from..].find(LOW_CONFIDENCE).map(|i| i + from) {
        let score_at = at + LOW_CONFIDENCE.len();
        let score = line[score_at..].split_once(']').and_then(|(n, _)| Some((n.parse().ok()?, n.len())));
        match score {
            Some((n, len)) => {
                confidence = Some(n);
                cut(line, at, score_at + len + 1);
            }
            None => from = score_at,
        }
    }
    confidence
}

/// Removes `start..end` and the one space before it.
fn cut(line: &mut String, start: usize, end: usize) {
    let start = if line[..start].ends_with(' ') { start - 1 } else { start };
    line.replace_range(start..end, "");
}
