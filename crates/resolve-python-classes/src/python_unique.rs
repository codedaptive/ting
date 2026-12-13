//! The one item of a sequence that must have exactly one.

/// The only item `items` yields, or `None` for none or several (the fork's `hits.length === 1 ? hits[0] : null`,
/// name-matcher.ts:28372 and :28422).
pub(crate) fn python_unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().then_some(first)
}
