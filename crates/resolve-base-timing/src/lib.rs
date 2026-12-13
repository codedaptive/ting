//! Track nested calls separately for each store context and thread.
use std::cell::RefCell;
thread_local! {
    /// The addresses of the contexts this thread is now inside a method of. A context is borrowed for the whole of
    /// a call, so its address cannot be reused by another context while its mark is held.
    static INSIDE: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
}

/// Marks this thread as inside one of the methods of the context at `context` (its address) while it lives,
/// unmarked on drop so a panicking body cannot leave the thread marked.
pub struct Outermost {
    context: usize,
}

impl Outermost {
    /// The mark, or `None` when this thread is already inside a method of the context at `context`.
    pub fn enter(context: usize) -> Option<Self> {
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
