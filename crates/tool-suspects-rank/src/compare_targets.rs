//! `compare_targets`: the order of the suspect targets.

use super::{compare_code_units, Suspect};
use std::cmp::Ordering;

/// Score desc, then edge count desc, then qualified name, then target id; text in UTF-16 code-unit order.
pub(crate) fn compare_targets(a: &Suspect, b: &Suspect) -> Ordering {
    b.score
        .cmp(&a.score)
        .then_with(|| b.edge_count.cmp(&a.edge_count))
        .then_with(|| compare_code_units(&a.target_qualified_name, &b.target_qualified_name))
        .then_with(|| compare_code_units(&a.target_id, &b.target_id))
}
