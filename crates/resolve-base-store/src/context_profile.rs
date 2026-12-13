//! `ContextProfile`: what a `StoreContext` was asked and what it read to answer.

use std::collections::BTreeMap;

/// The counts a `StoreContext` keeps of its own work, from `StoreContext::profile`: the time a run spends in the
/// context, split by what the resolvers asked and by what the context read to answer, so a profile can say where a
/// resolution's time goes and how often a memo answered. A method called inside another adds its call but no time,
/// so the methods' nanos sum to the time in the context, each nanosecond once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContextProfile {
    /// Per `ResolutionContext` method (`get_nodes_by_name`, ...): calls, memo hits, and time when called from
    /// outside the context's methods.
    pub methods: BTreeMap<&'static str, ReadCounts>,
    /// Per store read (`nodes_by_name`, `edges_out`, ...) and disk read (`disk:read_file`, ...) behind the methods:
    /// calls and time.
    pub reads: BTreeMap<&'static str, ReadCounts>,
}

/// One read's counts over a `StoreContext`'s life: a `ResolutionContext` method, or a store or disk read behind one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReadCounts {
    /// Times it was called.
    pub calls: u64,
    /// Calls a memo answered without reading the store or the disk (always 0 for a store or disk read). A first call
    /// answered empty from the known-names set makes no read by name and is not one: only a remembered answer counts.
    pub memo_hits: u64,
    /// Wall time spent in it, nanoseconds, the reads it made included. A method counts its time only when called from
    /// outside the context's methods; one called inside another adds its call but no time.
    pub nanos: u128,
}
