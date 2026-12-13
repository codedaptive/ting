//! `parallel_resolve_from_env`: the parallel-resolution kill switch, from the fork's `ResolverPool.tryCreate`
//! (`4fdda779`, `src/resolution/resolver-pool.ts`:199).

/// Whether resolution may run in parallel: `false` only when `CCTING_NO_PARALLEL_RESOLVE` is exactly `"1"`, as
/// the fork compares it (resolver-pool.ts:199). `env` reads one variable by name.
pub(crate) fn parallel_resolve_from_env(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env("CCTING_NO_PARALLEL_RESOLVE").as_deref() != Some("1")
}
