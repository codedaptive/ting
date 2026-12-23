use super::{ContextReads, StoreContext};

const KNOWN_NAMES_THRESHOLD: usize = 2048;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn known_name(&self, name: &str) -> Option<bool> {
        {
            let memo = self.memo.lock().ok()?;
            if !memo.keep_names {
                return None;
            }
            if let Some(names) = &memo.names {
                return Some(names.contains(name));
            }
            if memo.name_misses < KNOWN_NAMES_THRESHOLD {
                return None;
            }
        }
        let names = match self.read("distinct_node_names", || self.store.distinct_node_names()) {
            Ok(names) => names.into_iter().collect(),
            Err(err) => {
                self.keep(Err::<(), _>(err));
                return None;
            }
        };
        let mut memo = self.memo.lock().ok()?;
        Some(memo.names.insert(names).contains(name))
    }
}
