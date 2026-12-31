use std::cell::RefCell;
use std::time::Instant;

use super::{ContextReads, StoreContext};

thread_local! {
    /// The addresses of the contexts this thread is now inside a method of. A context is borrowed for the whole of
    /// a call, so its address cannot be reused by another context while its mark is held.
    static INSIDE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn method<T>(&self, name: &'static str, body: impl FnOnce() -> T) -> T {
        let Some(_outermost) = Outermost::enter(std::ptr::from_ref(self).addr()) else {
            let value = body();
            if let Ok(mut profile) = self.profile.lock() {
                profile.methods.entry(name).or_default().calls += 1;
            }
            return value;
        };
        let began = Instant::now();
        let value = body();
        self.add_counts(name, true, began);
        value
    }
}

/// Marks this thread as inside one of the methods of the context at `context` (its address) while it lives,
/// unmarked on drop so a panicking body cannot leave the thread marked.
pub(super) struct Outermost {
    context: usize,
}

impl Outermost {
    /// The mark, or `None` when this thread is already inside a method of the context at `context`.
    pub(super) fn enter(context: usize) -> Option<Self> {
        INSIDE.with_borrow_mut(|inside| {
            if inside.contains(&context) {
                return None;
            }
            inside.push(context);
            Some(Outermost { context })
        })
    }
}

impl Drop for Outermost {
    fn drop(&mut self) {
        INSIDE.with_borrow_mut(|inside| inside.retain(|&held| held != self.context));
    }
}
