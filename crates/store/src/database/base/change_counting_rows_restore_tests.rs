// codechi:test zut
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, Storage, StorageError};

use crate::database::base::change_counting_rows::ChangeCountingRows;
use crate::database::base::store_error::StoreError;

#[test]
fn change_counting_rows_restore_gives_back_only_the_held_error() {
    let kit = InMemoryStorage::new(EstateConfiguration::new(RowKey::nil(), BackendConfiguration::InMemory));
    let inner = kit.row_store();
    let cases: [(&str, fn(StorageError) -> StoreError, fn(&StoreError) -> bool, bool); 3] = [
        ("held text", StoreError::Kit, |e| matches!(e, StoreError::ReadOnly), false),
        (
            "other text",
            |_| StoreError::Kit(StorageError::BackendError { underlying: "disk full".into() }),
            |e| matches!(e, StoreError::Kit(StorageError::BackendError { underlying }) if underlying == "disk full"),
            true,
        ),
        ("not a kit error", |_| StoreError::PinBySetMetadata, |e| matches!(e, StoreError::PinBySetMetadata), true),
    ];
    for (case, input, expected, still_held) in cases {
        let rows = ChangeCountingRows::new(inner.as_ref(), None);
        let returned = rows.hold(StoreError::ReadOnly);
        let restored = rows.restore(input(returned));
        assert!(expected(&restored), "{case}: {restored:?}");
        assert_eq!(matches!(*rows.held.lock().unwrap(), Some(StoreError::ReadOnly)), still_held, "{case}");
    }
}
