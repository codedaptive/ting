//! `is_closer`: does this byte close a bracket group?

/// `]` and `)` always; `>` too in an angle-bracket list, unless it ends an `->` or `=>` inside a bound.
pub(super) fn is_closer(c: u8, angle: bool, previous: Option<u8>) -> bool {
    c == b']'
        || c == b')'
        || (angle && c == b'>' && previous != Some(b'-') && previous != Some(b'='))
}
