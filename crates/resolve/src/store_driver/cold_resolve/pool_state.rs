use super::{ChunkOut, RoundWork};
use std::{collections::VecDeque, sync::Arc};
#[derive(Default)]
pub(super) struct PoolState<'a> {
    pub(super) round: usize,
    pub(super) done: bool,
    pub(super) failed: bool,
    pub(super) work: Option<Arc<RoundWork<'a>>>,
    pub(super) completed: Vec<(usize, ChunkOut)>,
    pub(super) ticks: VecDeque<usize>,
    pub(super) finished: usize,
}
