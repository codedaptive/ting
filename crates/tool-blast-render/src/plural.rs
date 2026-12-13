//! `plural`: a count with its noun.

/// The fork's `plural` (render.ts:43): `n` and `one`, with an `s` added unless `n` is 1.
pub(crate) fn plural(n: usize, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// The fork's `depthLabel` (render.ts:45-47): `depth N`, or `full closure` for an unbounded walk.
pub(crate) fn depth_label(depth: Option<u32>) -> String {
    depth.map_or_else(|| "full closure".to_string(), |d| format!("depth {d}"))
}

/// The fork's `outsideFocusHeading` (shared/focus.ts:23-29): `## Outside focus (N)`, the heading line the
/// callers and impact tools print over the part of their answer outside the focus.
pub(crate) fn outside_focus_heading(count: usize) -> String {
    format!("## Outside focus ({count})")
}
