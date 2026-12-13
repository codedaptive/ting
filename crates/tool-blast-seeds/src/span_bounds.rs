//! `span_bounds`: the first and last line of an `L<start>-L<end>` span.

use regex::Regex;
use std::sync::LazyLock;

/// The `L<start>-L<end>` notation `BlastNode::span` carries.
static SPAN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^L([0-9]+)-L([0-9]+)$").unwrap_or_else(|err| panic!("invalid span regex: {err}"))
});

/// The fork's `spanBounds` (blast.ts:148-153): the span's start and end lines, or `None` when it is not in
/// `L<start>-L<end>` notation.
pub(crate) fn span_bounds(span: &str) -> Option<(u32, u32)> {
    let m = SPAN_RE.captures(span)?;
    Some((m[1].parse().ok()?, m[2].parse().ok()?))
}
