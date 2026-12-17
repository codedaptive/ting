// codechi:test rit
use super::SeedError;
use std::path::Path;
use store::location::DATABASE_FILENAME;
use store::StoreError;

#[test]
fn a_store_error_becomes_store_carrying_its_message() {
    let error = StoreError::NoIndex { path: Path::new("/no/such").join(DATABASE_FILENAME) };
    match SeedError::from(error) {
        SeedError::Store(message) => assert_eq!(message, format!("no index at /no/such/{DATABASE_FILENAME}")),
        other => panic!("expected Store, got {other:?}"),
    }
}
