use super::{ChunkOut, RoundWork};
use std::sync::Arc;
#[derive(Default)]
pub(super) struct PoolState<'a> {
    pub(super) round: usize,
    pub(super) done: bool,
    pub(super) failed: bool,
    pub(super) work: Option<Arc<RoundWork<'a>>>,
    pub(super) results: Vec<(usize, ChunkOut)>,
    pub(super) remaining: usize,
}
