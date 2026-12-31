use super::pool_start::PoolStart;
use super::StoreResolution;

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParallelResolution {
    pub run: StoreResolution,
    pub pool: PoolStart,
}
