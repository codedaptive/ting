//! `innermost`: the members of a set of containing symbols with no other member nested inside them.

use super::span::Span;

/// The fork's `innermost` (blast.ts:164-167): the members of `containing`, all of which contain the same lines,
/// with no other member strictly nested inside them. A changed line inside `Cache.get` is contained by both the
/// class and the method; seeding the class would report everyone who touches any part of `Cache`. Two members
/// with equal spans are both kept, since line numbers cannot tell them apart.
pub(crate) fn innermost<'a>(containing: &[&'a Span]) -> Vec<&'a Span> {
    containing
        .iter()
        .copied()
        .filter(|s| {
            !containing.iter().any(|o| {
                !std::ptr::eq(*o, *s)
                    && o.start >= s.start
                    && o.end <= s.end
                    && (o.start > s.start || o.end < s.end)
            })
        })
        .collect()
}
