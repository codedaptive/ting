use ::store::{CountReads, Store};

use super::waiting_count;

pub(crate) fn counted_value<T>(store: &Store, value: T) -> (T, usize) {
    let waiting = waiting_count(store.completion(), || CountReads::pending_references_count(store));
    (value, waiting)
}
