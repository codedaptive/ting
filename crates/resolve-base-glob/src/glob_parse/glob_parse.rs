use std::ops::Range;

/// Subexpressions borrow one UTF-16 buffer; delimiter lookup and deferred parsing avoid nesting on the call stack.
pub(in super::super) struct GlobParse<'a> {
    pub(in super::super) input: &'a [u16],
    pub(in super::super) ends: Vec<Option<usize>>,
    pub(in super::super) requests: Vec<(Range<usize>, usize, bool, bool)>,
}
