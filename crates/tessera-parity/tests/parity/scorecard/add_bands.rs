//! Adds one set of band counts into a running total.
use std::collections::BTreeMap;

/// Adds each (right, wrong) of `part` into the same key of `total`, element-wise.
pub fn add_bands(
    total: &mut BTreeMap<(&'static str, bool), (usize, usize)>,
    part: &BTreeMap<(&'static str, bool), (usize, usize)>,
) {
    for (key, (right, wrong)) in part {
        let sum = total.entry(*key).or_default();
        sum.0 += right;
        sum.1 += wrong;
    }
}
