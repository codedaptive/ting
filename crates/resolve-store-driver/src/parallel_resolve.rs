//! `ParallelResolve`: how `resolve_store_references_parallel` uses its resolver pool.

/// The pool's sizes and gate. The defaults are the fork's (resolver-pool.ts at 4fdda779).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParallelResolve {
    /// The pool's size, honoured up to 16 (the fork's cap on an explicit count, resolver-pool.ts:172-177); below 2
    /// no pool starts and the run is sequential. The caller sizes an automatic pool (capped at 4 in the fork,
    /// resolver-pool.ts:184-188).
    pub workers: usize,
    /// The most references a chunk holds, short of one atom: a run of one file's references longer than this is
    /// split only between references at different sites (from-node, line, column), so a chunk may pass it by the
    /// last atom added (`plan_chunks`).
    pub chunk: usize,
    /// The fewest pending references at the start of the run for the pool to start then; below it the run starts
    /// sequential and may start the pool later, once the observed rate projects enough work left.
    pub min_refs: usize,
}

impl Default for ParallelResolve {
    /// 4 workers (resolver-pool.ts:93 `MAX_RESOLVE_WORKERS`), chunks of 500 (:48 `CHUNK_SIZE`), and the pool started
    /// up front from 150_000 pending references (:59-66 `minRefsForPool`, whose pool boot costs more than it saves
    /// on smaller runs).
    fn default() -> Self {
        ParallelResolve {
            workers: 4,
            chunk: 500,
            min_refs: 150_000,
        }
    }
}
