//! `occurrences`: the fork's `indexOf` loops over a name (4fdda779 callback-synthesizer.ts:2268, 2386, 2426).

/// The byte offsets of `name` in `src` from `from` up to (not at or past) `end`, each search starting past the
/// last match, as the fork's `indexOf` loops step.
pub fn occurrences<'s>(
    src: &'s str,
    name: &'s str,
    from: usize,
    end: usize,
) -> impl Iterator<Item = usize> + 's {
    let mut next = Some(from);
    std::iter::from_fn(move || {
        let start = next?;
        let at = start + src.get(start..)?.find(name)?;
        next = Some(at + name.len().max(1));
        Some(at)
    })
    .take_while(move |&at| at < end)
}
