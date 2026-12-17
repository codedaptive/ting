//! `StoreContext::memoized`: a counted method answered from its memo, or read and remembered.

use super::context_memo::ContextMemo;
use resolve_base_cache::lru_memo::LruMemo;
use super::StoreContext;
use graph_data::GraphError;

impl StoreContext<'_> {
    /// The `ResolutionContext` method `method`'s answer for `key`: the remembered one when `memo` (picked out of the
    /// context's memos) holds it, counted as a memo hit; otherwise `load`'s (which counts its own reads),
    /// remembered. A failed `load` answers empty, its error kept for `errors.take()`, and is not remembered, so the
    /// next call reads again.
    pub(super) fn memoized<V: Clone + Default>(
        &self,
        method: &'static str,
        key: &str,
        memo: fn(&mut ContextMemo) -> &mut LruMemo<V>,
        load: impl FnOnce() -> Result<V, GraphError>,
    ) -> V {
        self.method(method, || {
            let hit = self.memo.lock().ok().and_then(|mut m| memo(&mut m).get(key));
            if let Some(value) = hit {
                self.memo_hit(method);
                return value;
            }
            match load() {
                Ok(value) => {
                    if let Ok(mut m) = self.memo.lock() {
                        memo(&mut m).insert(key, value.clone());
                    }
                    value
                }
                Err(err) => self.errors.keep(Err(err)),
            }
        })
    }
}
