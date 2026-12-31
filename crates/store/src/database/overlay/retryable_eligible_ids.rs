use std::collections::{BTreeSet, HashMap};

use super::retryable_candidate::RetryableCandidate;
use crate::database::writes::receiver_name::receiver_name;

type Rows = Vec<(usize, i64)>;

#[derive(Default)]
struct Population {
    tail: Rows,
    whole: Rows,
    member: Rows,
    receiver: Rows,
}

pub(in crate::database) fn retryable_eligible_ids(
    base: &[RetryableCandidate],
    overlay: &[RetryableCandidate],
    names: &[&str],
    per_name_ceiling: usize,
    per_module_ceiling: usize,
) -> (BTreeSet<i64>, BTreeSet<i64>) {
    let mut groups: HashMap<_, _> = names.iter().map(|&name| (name, Population::default())).collect();
    for (side, candidates) in [base, overlay].into_iter().enumerate() {
        for candidate in candidates {
            group(&mut groups, candidate, (side, candidate.row_id));
        }
    }
    let mut eligible: [BTreeSet<i64>; 2] = Default::default();
    for (name, group) in groups {
        let shared = group.tail.len().saturating_add(group.member.len());
        let tail_allowed = if name.starts_with("module:") {
            group.tail.len() <= per_module_ceiling
        } else {
            shared <= per_name_ceiling
        };
        for (allowed, rows) in [
            (tail_allowed, group.tail),
            (shared <= per_name_ceiling, group.member),
            (group.whole.len() <= per_name_ceiling, group.whole),
            (group.receiver.len() <= per_name_ceiling, group.receiver),
        ] {
            if allowed {
                for (side, id) in rows {
                    eligible[side].insert(id);
                }
            }
        }
    }
    let [base, overlay] = eligible;
    (base, overlay)
}

fn group(groups: &mut HashMap<&str, Population>, candidate: &RetryableCandidate, row: (usize, i64)) {
    if let Some(group) = groups.get_mut(candidate.name_tail.as_str()) {
        group.tail.push(row);
    }
    if !candidate.module_parked {
        return;
    }
    let name = candidate.key.reference_name.as_str();
    if let Some(group) = groups.get_mut(name) {
        group.whole.push(row);
    }
    let Some((receiver, _)) = name.split_once('.') else {
        return;
    };
    if let Some(group) = groups.get_mut(candidate.member_tail.as_str()) {
        group.member.push(row);
    }
    if receiver_name(receiver) {
        if let Some(group) = groups.get_mut(receiver) {
            group.receiver.push(row);
        }
    }
}
