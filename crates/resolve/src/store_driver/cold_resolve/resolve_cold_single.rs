use super::{absorb_batch::absorb_batch, ColdRun, ColdTally};
use crate::store_driver::parallel_chunks::resolve_chunk;
use ::resolve_base::import_resolver::JsImportResolver;
pub(super) fn resolve_cold_single(
    run: &ColdRun<'_>,
    tally: &mut ColdTally,
    progress: &mut dyn FnMut(usize),
) {
    let _tests = ::shared::DeclaredTests::enter(run.ctx.declared_test_paths().clone());
    let imports = JsImportResolver::new();
    let resolver = run.resolver(&imports);
    let mut done = 0;
    for (refs, update) in [(&run.prereqs, true), (&run.dependents, false)] {
        for batch in refs.chunks(run.batch_size) {
            let chunk = resolve_chunk(&resolver, batch, &mut |n| {
                done += n;
                progress(done);
            });
            absorb_batch(run.ctx, batch, chunk, update, tally);
        }
    }
}
