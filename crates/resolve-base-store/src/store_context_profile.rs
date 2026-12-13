//! `StoreContext::profile`.

use super::{ContextProfile, StoreContext};
use std::time::Instant;
use super::ReadCounts;
use resolve_base_timing::Outermost;

impl StoreContext<'_> {
    /// The counts of every method call and every store and disk read the context made so far.
    pub fn profile(&self) -> ContextProfile {
        self.profile.lock().map(|p| p.clone()).unwrap_or_default()
    }
}

impl StoreContext<'_> {
    /// Runs the store or disk read `name`, counting the call and its time in the profile.
    pub(super) fn read<T>(&self, name: &'static str, read: impl FnOnce() -> T) -> T {
        let began = Instant::now();
        let value = read();
        self.add_counts(name, false, began);
        value
    }
}

impl StoreContext<'_> {
    /// Counts one call of `name`, begun at `began`, in the profile's method table (`is_method`) or read table.
    pub(super) fn add_counts(&self, name: &'static str, is_method: bool, began: Instant) {
        let nanos = began.elapsed().as_nanos();
        if let Ok(mut profile) = self.profile.lock() {
            let table = if is_method {
                &mut profile.methods
            } else {
                &mut profile.reads
            };
            let counts: &mut ReadCounts = table.entry(name).or_default();
            counts.calls += 1;
            counts.nanos += nanos;
        }
    }
}

impl StoreContext<'_> {
    /// Counts a memo hit for the method `name` (`method` counts its call, and its time when outermost).
    pub(super) fn memo_hit(&self, name: &'static str) {
        if let Ok(mut profile) = self.profile.lock() {
            profile.methods.entry(name).or_default().memo_hits += 1;
        }
    }
}

impl StoreContext<'_> {
    /// Runs the `ResolutionContext` method `name`'s body, counting the call in the profile. Its time is counted only
    /// when called from outside the context's methods; a method called inside another of the same context on the
    /// same thread adds its call but no time, so the methods' nanos sum to the time in the context, each nanosecond
    /// once.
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
