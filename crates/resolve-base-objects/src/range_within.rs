//! `range_within`: whether one node's source range lies inside another's (fork name-matcher.ts:15399).

use ::shared_model::Node;

/// True when `inner`'s source range lies within `outer`'s: by lines, then by columns on a shared first or last line
/// (fork name-matcher.ts:15399-15406).
pub fn range_within(inner: &Node, outer: &Node) -> bool {
    if inner.start_line < outer.start_line || inner.end_line > outer.end_line {
        return false;
    }
    if inner.start_line == outer.start_line && inner.start_column < outer.start_column {
        return false;
    }
    !(inner.end_line == outer.end_line && inner.end_column > outer.end_column)
}
