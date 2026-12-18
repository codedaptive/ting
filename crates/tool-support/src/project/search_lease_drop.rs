use super::SearchLease;
use std::sync::PoisonError;

fn idle_cap() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

impl Drop for SearchLease<'_> {
    fn drop(&mut self) {
        let Some(reader) = self.reader.take() else {
            return;
        };
        let cap = idle_cap();
        let mut idle = self.project.search.lock().unwrap_or_else(PoisonError::into_inner);
        if idle.len() < cap {
            idle.push(reader);
        }
    }
}
