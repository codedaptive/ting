use std::ops::ControlFlow;
use std::time::Duration;

use super::parallel_resolve::ParallelResolve;
use super::resolver_pool::ResolverPool;
use super::StoreResolution;
use crate::driver::ReferenceResolver;
use ::resolve_base::store_context::StoreContext;
use ::store::Store;

pub(super) struct ParallelRun<'r, 'scope> {
    pub(super) store: &'r Store,
    pub(super) ctx: &'r StoreContext<'r>,
    pub(super) resolver: &'r ReferenceResolver<'r>,
    pub(super) options: ParallelResolve,
    pub(super) fan_out_from: usize,
    pub(super) total: usize,
    pub(super) start: &'r mut dyn FnMut(usize) -> Option<ResolverPool<'scope>>,
    pub(super) pool: Option<ResolverPool<'scope>>,
    pub(super) engage_tried: bool,
    pub(super) sequential_time: Duration,
    pub(super) sequential_refs: usize,
    pub(super) batches_since_idle: usize,
    pub(super) out: StoreResolution,
    pub(super) progress: &'r mut dyn FnMut(usize) -> ControlFlow<()>,
}
