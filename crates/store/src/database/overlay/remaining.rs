pub(super) fn remaining(base: usize, hidden: i64) -> usize {
    let count = usize::try_from(hidden.unsigned_abs()).unwrap_or(usize::MAX);
    if hidden < 0 { base + count } else { base.saturating_sub(count) }
}
