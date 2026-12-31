use std::collections::HashMap;

use ::shared::UnresolvedReference;
use crate::database::keys::ReferenceKey;

pub(in crate::database) fn key_complete_batches(
    references: &[UnresolvedReference],
    at_least: usize,
) -> Vec<&[UnresolvedReference]> {
    let mut last = HashMap::new();
    for (i, reference) in references.iter().enumerate() {
        last.insert(ReferenceKey::from(reference), i);
    }
    let mut batches = Vec::new();
    let mut start = 0;
    let mut end = 0;
    for (i, reference) in references.iter().enumerate() {
        end = end.max(last[&ReferenceKey::from(reference)]);
        if i == end && i + 1 - start >= at_least {
            batches.push(&references[start..=i]);
            start = i + 1;
        }
    }
    if start < references.len() {
        batches.push(&references[start..]);
    }
    batches
}
