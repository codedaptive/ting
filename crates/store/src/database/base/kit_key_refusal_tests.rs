// codechi:test zut
use persistence_kit::StorageError;

use super::kit_key_refusal::kit_key_refusal;
use super::kit_refusal_fixtures::{backend, unavailable, ADMISSION_REFUSAL, EE_KEY_REFUSAL};

#[test]
fn only_the_kit_key_refusals_are_recognised() {
    let constraint = |detail: &str| StorageError::ConstraintViolation {
        detail: detail.into(),
    };
    for (error, refusal) in [
        (backend(EE_KEY_REFUSAL), true),
        (backend("install key at /x/db.key is unavailable: <detail>"), true),
        (backend("install key path /x/db.key is occupied (directory), not a key file. ..."), true),
        (backend("install key at /x/db.key is 7 bytes, expected 32"), true),
        (unavailable(ADMISSION_REFUSAL), true),
        (backend("sqlite open: disk I/O error"), false),
        (backend("file is not a database"), false),
        (backend(""), false),
        (unavailable("sqlite open: disk I/O error"), false),
        (unavailable("file is not a database"), false),
        (unavailable(""), false),
        (constraint("install key"), false),
        (constraint("estate key"), false),
    ] {
        assert_eq!(kit_key_refusal(&error), refusal, "{error:?}");
    }
}
