use super::context_memo::ContextMemo;
use crate::lru_memo::LruMemo;
use super::{ContextReads, StoreContext};
use ::store::StoreError;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn memoized<V: Clone + Default>(
        &self,
        method: &'static str,
        key: &str,
        memo: fn(&mut ContextMemo) -> &mut LruMemo<V>,
        load: impl FnOnce() -> Result<V, StoreError>,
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
                Err(err) => self.keep(Err(err)),
            }
        })
    }
}
