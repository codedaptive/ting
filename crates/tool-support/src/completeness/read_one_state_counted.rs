use ::store::{StateRead, Store, StoreError};

use super::{counted_value, split_counted};

pub fn read_one_state_counted<T>(
    store: &Store,
    mut read: impl FnMut(&Store) -> Result<T, StoreError>,
) -> Result<(StateRead<T>, usize), StoreError> {
    store.read_one_state(|s| Ok(counted_value(s, read(s)?))).map(split_counted)
}
