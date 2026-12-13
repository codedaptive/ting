//! The comparer: every difference between two answer sets, by tool and query.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;

/// Every way `left` and `right` disagree, in answer-key order: a key only one side answers, or a key both answer
/// with different text (reported at its first differing line). Texts are compared exactly; normalising them is
/// the normaliser's job, done before the sets are written.
pub fn compare_answer_sets(left: &AnswerSet, right: &AnswerSet) -> Vec<Difference> {
    let mut keys: Vec<_> = left.keys().chain(right.keys()).collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .filter_map(|key| match (left.get(key), right.get(key)) {
            (Some(l), Some(r)) if l == r => None,
            (Some(l), Some(r)) => Some(first_difference(key.clone(), l, r)),
            (Some(_), None) => Some(Difference::MissingRight { key: key.clone() }),
            (None, Some(_)) => Some(Difference::MissingLeft { key: key.clone() }),
            (None, None) => None,
        })
        .collect()
}

/// The first line at which two unequal texts differ. A side with fewer lines reads as empty past its end; texts
/// that differ only in a final newline differ at the line after the last.
fn first_difference(key: AnswerKey, left: &str, right: &str) -> Difference {
    let l: Vec<&str> = left.split('\n').collect();
    let r: Vec<&str> = right.split('\n').collect();
    let at = (0..l.len().max(r.len()))
        .find(|&i| l.get(i) != r.get(i))
        .unwrap_or(0);
    Difference::Differs {
        key,
        line: at + 1,
        left: l.get(at).unwrap_or(&"").to_string(),
        right: r.get(at).unwrap_or(&"").to_string(),
    }
}
