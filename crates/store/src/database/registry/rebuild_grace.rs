pub(super) fn rebuild_grace(rebuilt_at: Option<i64>, now: i64, grace: i64) -> Option<i64> {
    let until = rebuilt_at?.saturating_add(grace);
    (now < until).then_some(until)
}
