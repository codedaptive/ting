use ::shared::UnresolvedReference;
use std::{ops::Range, sync::atomic::AtomicUsize};
pub(super) struct RoundWork<'a> {
    pub(super) refs: &'a [UnresolvedReference],
    pub(super) ranges: Vec<Range<usize>>,
    pub(super) next: AtomicUsize,
}
