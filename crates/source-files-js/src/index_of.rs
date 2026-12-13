//! `index_of`: JavaScript's `indexOf(needle, from)`.

/// The first offset at or after `from` where `needle` starts in `hay`, or None (JavaScript's `-1`), as
/// `String.prototype.indexOf` finds it; an empty `needle` is found at `from`. None when `from` is past the end.
/// Works on a `js_view` or on the UTF-16 units themselves; a needle with non-ASCII units must be looked for in the
/// units, as the view folds them together.
pub fn index_of<T: PartialEq>(hay: &[T], needle: &[T], from: usize) -> Option<usize> {
    let rest = hay.get(from..)?;
    if needle.is_empty() {
        return Some(from);
    }
    rest.windows(needle.len()).position(|w| w == needle).map(|at| at + from)
}
