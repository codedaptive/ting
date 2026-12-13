//! The verdict on two answers to one core query (ADR 0029).
use std::collections::BTreeSet;

use crate::core_entries::core_entries;
use crate::core_verdict::CoreVerdict;
use crate::said_none::said_none;

/// Same when both answers show the same entries (core_entries), whatever their wording. Two answers with no
/// entries are Same only when both said there are none (said_none), else NoEntries, a failure. Otherwise Differ,
/// with the entries only each side shows.
pub fn judge_core_answer(left: &str, right: &str) -> CoreVerdict {
    let (l, r) = (core_entries(left), core_entries(right));
    if l == r && !l.is_empty() {
        return CoreVerdict::Same;
    }
    if l == r {
        return if said_none(left) && said_none(right) { CoreVerdict::Same } else { CoreVerdict::NoEntries };
    }
    let only = |a: &BTreeSet<_>, b: &BTreeSet<_>| a.difference(b).cloned().collect();
    CoreVerdict::Differ { only_left: only(&l, &r), only_right: only(&r, &l) }
}
