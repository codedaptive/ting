// codechi:test zut
use std::fmt::Display;

use persistence_kit::StorageError;

use crate::database::base::backend_error::backend_error;
use crate::database::base::store_error::StoreError;

#[test]
fn backend_error_carries_the_text() {
    let cases: [(Box<dyn Display>, &str); 2] = [
        (Box::new("disk full"), "disk full"),
        (Box::new(StoreError::ReadOnly), "the index was opened for reading; writes need the builder"),
    ];
    for (error, expected) in cases {
        let StorageError::BackendError { underlying } = backend_error(error) else {
            panic!("{expected}: not a BackendError");
        };
        assert_eq!(underlying, expected);
    }
}
