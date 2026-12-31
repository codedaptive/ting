use std::collections::HashMap;

use crate::database::keys::ReferenceKey;

pub(super) fn pair_copies(
    copies: &[(i64, ReferenceKey, usize)],
    groups: &HashMap<ReferenceKey, Vec<Option<i64>>>,
    hidden: impl Fn(&str) -> bool,
) -> Vec<(i64, i64)> {
    copies
        .iter()
        .filter_map(|(local, key, ordinal)| {
            let base_id = (*groups.get(key)?.get(*ordinal)?)?;
            (!hidden(&key.from_node_id)).then_some((*local, base_id))
        })
        .collect()
}
