//! `cached_table`: a resolver's route table, rebuilt only when its route nodes change (fork
//! frameworks/sveltekit-router.ts:75-80 and vue-router.ts:251-256), shared by the SvelteKit and Vue Router resolvers.

use ::shared_model::Node;
use std::sync::{Mutex, MutexGuard};

/// The locked cache, its table current for `nodes`: when they differ from the nodes the table was built from, the
/// table is rebuilt with `build` and both are stored; when they are equal, `build` is not called. A poisoned lock is
/// recovered, since the cache holds no invariant a panic could break that a rebuild would not restore. The fork caches
/// per context keyed on the node array's identity; `ResolutionContext` has no identity, so callers read the nodes on
/// every call and the cache compares them.
pub fn cached_table<T>(
    cache: &Mutex<(Vec<Node>, T)>,
    nodes: Vec<Node>,
    build: impl FnOnce(&[Node]) -> T,
) -> MutexGuard<'_, (Vec<Node>, T)> {
    let mut guard = cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.0 != nodes {
        let table = build(&nodes);
        *guard = (nodes, table);
    }
    guard
}
