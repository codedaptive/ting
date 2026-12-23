pub(super) const LAYER_RESOLVE_BATCH: usize = 500;

pub(super) fn layer_resolve_batch(resolve_batch: usize) -> usize {
    match resolve_batch {
        0 => LAYER_RESOLVE_BATCH,
        explicit => explicit,
    }
}
