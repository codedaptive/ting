use super::super::GlobNode;
use super::GlobParse;
use std::ops::Range;

pub(in super::super) fn defer_glob(
    parser: &mut GlobParse<'_>,
    range: Range<usize>,
    depth: usize,
    grouped: bool,
    fastpath: bool,
) -> GlobNode {
    let slot = parser.requests.len();
    parser.requests.push((range, depth, grouped, fastpath));
    GlobNode::Reference(slot)
}
