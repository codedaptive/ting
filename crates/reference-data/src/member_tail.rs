//! `member_tail`: the member a reference names, after its last dot.

/// What follows the last `.` of `reference_name` (`store.get` gives `get`), or the whole name when it has no dot;
/// a name ending in a dot gives `""`. This is the value of the fork's `MEMBER_TAIL_SQL` expression
/// (`reference-tail.ts`), which its `idx_unresolved_failed_module_member` index spells. A PersistenceKit index
/// cannot key on an expression, so the store writes this value into `unresolved_refs.member_tail`, the column the
/// store's own partial `idx_unresolved_failed_module_member` keys on.
pub fn member_tail(reference_name: &str) -> &str {
    reference_name.rsplit_once('.').map_or(reference_name, |(_, tail)| tail)
}
