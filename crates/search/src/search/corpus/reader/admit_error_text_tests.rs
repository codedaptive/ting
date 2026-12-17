// codechi:test rit
//! Error text for admitting an existing search sidecar.

use std::path::Path;

use persistence_kit::StorageError;
use store::location::AdmitError;

use super::admit_error_text::admit_error_text;

#[test]
fn zut_admit_error_text_names_the_path_and_the_cause() {
    let path = Path::new("/tmp/tessera/sidecar.db");
    for (case, error, expected) in [
        (
            "not UTF-8",
            AdmitError::NotUtf8,
            "search sidecar: /tmp/tessera/sidecar.db is not UTF-8",
        ),
        (
            "kit error",
            AdmitError::Kit(StorageError::BackendUnavailable {
                reason: "begin broke".into(),
            }),
            "search sidecar: opening /tmp/tessera/sidecar.db: backend unavailable: begin broke",
        ),
    ] {
        assert_eq!(admit_error_text(path, error), expected, "{case}");
    }
}

mod integration {
    use ::shared::test_support::TempDir;
    use store::location::admit_existing;

    use super::super::reader_busy_timeout::READER_BUSY_TIMEOUT_SECS;

    #[test]
    fn zit_admit_existing_on_a_missing_sidecar_is_none_and_creates_no_file() {
        let dir = TempDir::new("admit-sidecar-missing");
        let path = dir.join("sidecar.db");

        assert!(matches!(
            admit_existing(&path, READER_BUSY_TIMEOUT_SECS),
            Ok(None)
        ));
        assert!(!path.exists());
        assert!(!dir.join("sidecar.db-wal").exists());
        assert!(!dir.join("sidecar.db-shm").exists());
    }
}
