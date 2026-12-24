// codechi:test zut
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, Storage, StorageError};

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::store_error::StoreError;

#[test]
fn change_counting_rows_hold_passes_kit_errors_and_holds_the_rest() {
    let kit = InMemoryStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::InMemory));
    let inner = kit.row_store();
    let cases: [(StoreError, &str, bool); 2] = [
        (StoreError::Kit(StorageError::BackendError { underlying: "disk full".into() }), "disk full", false),
        (StoreError::ReadOnly, "the index was opened for reading; writes need the builder", true),
    ];
    for (error, expected, held_read_only) in cases {
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        let StorageError::BackendError { underlying } = rows.hold(error) else {
            panic!("{expected}: not a BackendError");
        };
        assert_eq!(underlying, expected);
        let held = rows.held.lock().unwrap();
        assert_eq!(matches!(*held, Some(StoreError::ReadOnly)), held_read_only, "{expected}");
        assert_eq!(held.is_some(), held_read_only, "{expected}");
    }
}
