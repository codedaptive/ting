use super::{ChunkOut, RoundWork};
use std::{collections::VecDeque, sync::Arc};
#[derive(Default)]
pub(super) struct PoolState<'a> {
    pub(super) round: usize,
    pub(super) done: bool,
    pub(super) failed: bool,
    pub(super) work: Option<Arc<RoundWork<'a>>>,
    pub(super) completed: VecDeque<(usize, usize, ChunkOut)>,
    pub(super) finished: usize,
}
