use super::*;

pub(super) fn ms(nanos: u128) -> f64 {
    nanos as f64 / 1e6
}

pub(super) fn print_profile(profile: &ContextProfile, refs: usize) {
    println!("| read | calls | per ref | memo hits | hit rate | total ms | us per call |");
    println!("|---|---|---|---|---|---|---|");
    let tables = [("method", &profile.methods), ("store/disk", &profile.reads)];
    for (label, table) in tables {
        for (name, c) in table.iter() {
            let rate = c.memo_hits as f64 / c.calls.max(1) as f64 * 100.0;
            let per_call = c.nanos as f64 / c.calls.max(1) as f64 / 1e3;
            let per_ref = c.calls as f64 / refs.max(1) as f64;
            println!("| {label} {name} | {} | {per_ref:.2} | {} | {rate:.1}% | {:.1} | {per_call:.1} |", c.calls, c.memo_hits, ms(c.nanos));
        }
    }
}

/// Every `SAMPLE`th reference resolved on its own: (count, total ns) for the resolved and for the failing ones.
pub(super) fn sample(ctx: &StoreContext<'_>, imports: &JsImportResolver, refs: &[UnresolvedReference]) -> [(usize, u128); 2] {
    let resolver = ReferenceResolver::new(ctx).with_imports(imports);
    let mut out = [(0, 0); 2];
    for r in refs.iter().step_by(SAMPLE) {
        let began = Instant::now();
        let r = UnresolvedRef::from_reference(r, ctx as &dyn ResolutionContext);
        let slot = usize::from(resolver.resolve_one(&r).is_none());
        out[slot].0 += 1;
        out[slot].1 += began.elapsed().as_nanos();
    }
    out
}

/// The time spent in the context's methods so far.
pub(super) fn context_nanos(profile: &ContextProfile) -> u128 {
    profile.methods.values().map(|c| c.nanos).sum()
}

/// One line per persisted batch, from the progress reports: references, wall time, time in the context.
pub(super) fn print_batches(batches: &[(usize, std::time::Duration, u128)]) {
    let mut last = (0, 0.0, 0);
    for &(tried, at, nanos) in batches {
        let wall = at.as_secs_f64() * 1e3;
        println!("batch: {} references, {:.0} ms, {:.0} ms in the context", tried - last.0, wall - last.1, ms(nanos - last.2));
        last = (tried, wall, nanos);
    }
}

/// The names the references look up most, by the nodes a by-name lookup of the name's last segment returns times
/// the references naming it: an estimate of the nodes the by-name answers copy, the ten largest.
pub(super) fn print_fan_out(ctx: &StoreContext<'_>, refs: &[UnresolvedReference]) {
    let mut by_name: std::collections::HashMap<&str, usize> = Default::default();
    for r in refs {
        let tail = r.reference_name.rsplit(['.', ':']).next().unwrap_or(&r.reference_name);
        *by_name.entry(tail).or_default() += 1;
    }
    let mut rows: Vec<(usize, usize, &str)> =
        by_name.into_iter().map(|(name, n)| (n * ctx.get_nodes_by_name(name).len(), n, name)).collect();
    rows.sort_unstable_by(|a, b| b.cmp(a));
    let total: usize = rows.iter().map(|r| r.0).sum();
    println!("by-name fan-out: {total} nodes over {} names", rows.len());
    for (nodes, n, name) in rows.iter().take(10) {
        println!("  {name}: {n} references x {} nodes", nodes / n.max(&1));
    }
}
