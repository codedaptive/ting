use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;
use ::shared::{Edge, UnresolvedReference};
use super::{resolve_store_references_with_progress, StoreResolution};
use std::ops::ControlFlow;

pub(super) fn sequential(t: &TempStore, batch_size: usize) -> StoreResolution {
    let ctx = StoreContext::new(&t.store, t.root());
    let imports = JsImportResolver::new();
    resolve_store_references_with_progress(&t.store, &ctx, Some(&imports), batch_size, &mut |_| ControlFlow::Continue(())).unwrap()
}

pub(super) fn snapshot(t: &TempStore, original: &[UnresolvedReference]) -> Vec<(Vec<Edge>, Vec<UnresolvedReference>)> {
    original.iter().map(|r| {
        (t.store.edges_out(&r.from_node_id, &[]).unwrap(),
         t.store.references_from(&r.from_node_id, &[r.reference_kind]).unwrap())
    }).collect()
}

pub(super) fn pending(t: &TempStore) -> Vec<UnresolvedReference> {
    t.store.pending_references_after(0, 100_000, None).unwrap()
}
