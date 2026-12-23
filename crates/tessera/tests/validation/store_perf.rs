//! The release measurement of store-backed resolution: copies of each workspace crate's `src/` cold-built by sync's
//! `index_repo` with resolution off, then `resolve_store_references_with_progress` over a `StoreContext` timed per
//! batch and in total, its `ContextProfile` printed as a table, and a digest of every stored edge printed so two
//! runs can be compared: once with every memo off (the baseline) and once with the default bounds. After each run,
//! every tenth reference is resolved again on its own (nothing written) to time a resolved and a failing reference
//! apart, and the names with the largest by-name answers are listed.
//!
//! Run it by hand, one test at a time (the validation target builds in release): `make zone-test-one
//! DIR=crates/tessera/tests/validation CARGO_TEST_ARGS="-- --ignored --nocapture --test-threads=1 store_perf"`. `CCTING_PERF_SRC` names another tree to copy instead of
//! each workspace crate's `src/`.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::Instant;

use ::resolve_base::context::ResolutionContext;
use ::resolve::driver::ReferenceResolver;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::ContextProfile;
use ::resolve_base::store_context::MemoBounds;
use ::resolve_base::store_context::StoreContext;
use ::resolve::store_driver::resolve_store_references_with_progress;
use ::resolve_base::types::UnresolvedRef;
use ::shared::UnresolvedReference;
use ::store::Store;
use ::index::index_repo;
use ::index::IndexOptions;
use ::index::NoSearchSink;

/// Fixed batch and `pending()` page size for comparable measurement runs; independent of sync's
/// `DEFAULT_RESOLVE_BATCH`, which may differ.
const BATCH: usize = 5_000;

/// Every `SAMPLE`th pending reference is timed on its own after the run.
const SAMPLE: usize = 10;

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).expect("create a folder");
    for entry in std::fs::read_dir(from).expect("read a folder") {
        let entry = entry.expect("a folder entry");
        let target = to.join(entry.file_name());
        if entry.file_type().expect("a file type").is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy a file");
        }
    }
}

/// Every pending reference, in row order.
fn pending(store: &Store) -> Vec<UnresolvedReference> {
    let (mut all, mut after) = (Vec::new(), 0);
    loop {
        let batch = store.pending_references_after(after, BATCH, None).expect("pending");
        let Some(last) = batch.last().and_then(|r| r.row_id) else {
            return all;
        };
        after = last;
        all.extend(batch);
    }
}

/// The number of stored edges and a digest of them, sorted.
fn edge_digest(store: &Store) -> (usize, u64) {
    let mut rows = Vec::new();
    for file in store.all_files().expect("files") {
        let nodes = store.nodes_by_file(&file.path).expect("nodes");
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        for e in store.edges_out_of(&ids, &[]).expect("edges") {
            let meta = e.metadata.map(|m| serde_json::Value::Object(m).to_string());
            rows.push(format!("{} {} {} {:?} {:?} {meta:?} {:?}", e.kind.as_str(), e.source, e.target, e.line, e.column, e.provenance));
        }
    }
    rows.sort();
    let mut hasher = DefaultHasher::new();
    rows.hash(&mut hasher);
    (rows.len(), hasher.finish())
}

fn ms(nanos: u128) -> f64 {
    nanos as f64 / 1e6
}

fn print_profile(profile: &ContextProfile, refs: usize) {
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
fn sample(ctx: &StoreContext<'_>, imports: &JsImportResolver, refs: &[UnresolvedReference]) -> [(usize, u128); 2] {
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
fn context_nanos(profile: &ContextProfile) -> u128 {
    profile.methods.values().map(|c| c.nanos).sum()
}

/// One line per persisted batch, from the progress reports: references, wall time, time in the context.
fn print_batches(batches: &[(usize, std::time::Duration, u128)]) {
    let mut last = (0, 0.0, 0);
    for &(tried, at, nanos) in batches {
        let wall = at.as_secs_f64() * 1e3;
        println!("batch: {} references, {:.0} ms, {:.0} ms in the context", tried - last.0, wall - last.1, ms(nanos - last.2));
        last = (tried, wall, nanos);
    }
}

/// The names the references look up most, by the nodes a by-name lookup of the name's last segment returns times
/// the references naming it: an estimate of the nodes the by-name answers copy, the ten largest.
fn print_fan_out(ctx: &StoreContext<'_>, refs: &[UnresolvedReference]) {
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

/// The whole measurement, the context's memos sized by `bounds`; `label` names the run in the output.
fn measure(label: &str, bounds: MemoBounds) {
    println!("== {label}");
    let dir = std::env::temp_dir().join(format!("tessera-store-perf-{label}-{}", std::process::id()));
    let root = dir.join("root");
    if let Some(source) = std::env::var_os("CCTING_PERF_SRC") {
        copy_tree(Path::new(&source), &root.join("src"));
    } else {
        for entry in std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).expect("read crates") {
            let entry = entry.expect("a crate entry");
            let src = entry.path().join("src");
            if src.is_dir() {
                copy_tree(&src, &root.join(entry.file_name()).join("src"));
            }
        }
    }
    let store = Store::open_writer(&dir.join("index").join("ccting.db")).expect("open the store");
    let options = IndexOptions { files_per_batch: 200, resolve: false, ..IndexOptions::default() };
    let began = Instant::now();
    let built = index_repo(&root, &store, &options, &mut NoSearchSink, &mut |_| {}, None).expect("index");
    println!("build without resolution: {} files, {:.2} s", built.files_indexed, began.elapsed().as_secs_f64());
    let refs = pending(&store);
    let ctx = StoreContext::with_memo_bounds(&store, &root, bounds);
    let imports = JsImportResolver::new();
    let began = Instant::now();
    let mut batches = Vec::new();
    let mut report = |tried: usize| {
        batches.push((tried, began.elapsed(), context_nanos(&ctx.profile())));
        std::ops::ControlFlow::Continue(())
    };
    let run = resolve_store_references_with_progress(&store, &ctx, Some(&imports), BATCH, &mut report)
        .expect("resolve");
    let took = began.elapsed();
    print_batches(&batches);
    let profile = ctx.profile();
    let in_context = context_nanos(&profile);
    println!("references: {}, resolved {}, parked {}, edges written {}", run.stats.total, run.stats.resolved, run.parked, run.edges);
    println!("resolution: {:.2} s, {:.3} ms per reference; in the context {:.2} s", took.as_secs_f64(), took.as_secs_f64() * 1e3 / refs.len().max(1) as f64, ms(in_context) / 1e3);
    print_profile(&profile, refs.len());
    let (edges, digest) = edge_digest(&store);
    println!("stored edges: {edges}, digest {digest:016x}");
    let [hit, miss] = sample(&ctx, &imports, &refs);
    let each = |(n, t): (usize, u128)| t as f64 / n.max(1) as f64 / 1e3;
    println!("sampled 1 in {SAMPLE}: {} resolved at {:.1} us each, {} failing at {:.1} us each", hit.0, each(hit), miss.0, each(miss));
    print_fan_out(&ctx, &refs);
    drop(store);
    let _ = std::fs::remove_dir_all(&dir);
}

/// The baseline: every memo off (`MemoBounds::none()`), so each call reads the store or the disk.
#[test]
#[ignore = "slow: a release measurement over copies of each crate's src/ (minutes without memos); run by hand"]
fn store_perf_without_memos() {
    measure("without-memos", MemoBounds::none());
}

/// The context as a build makes it (`StoreContext::new`, the default bounds).
#[test]
#[ignore = "slow: a release measurement over copies of each crate's src/; run by hand"]
fn store_perf_with_memos() {
    measure("with-memos", MemoBounds::default());
}
