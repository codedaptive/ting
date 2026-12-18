// codechi:test zit
use persistence_kit::{SchemaDeclaration, Storage};

use super::super::check_sidecar_version::check_sidecar_version;
use ::shared::test_support::TempDir;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::search_schema_version::SEARCH_SCHEMA_VERSION;
use crate::search::corpus::sidecar_storage::sidecar_storage;

#[test]
fn a_recorded_version_up_to_this_tesseras_is_returned_and_a_newer_one_refused() {
    for (recorded, refused) in [
        (SEARCH_SCHEMA_VERSION, false),
        (SEARCH_SCHEMA_VERSION + 1, true),
    ] {
        let dir = TempDir::new("check-sidecar-version");
        let sidecar = dir.join("ccting-search.db");
        let storage = sidecar_storage(&sidecar, 1.0).unwrap();
        storage
            .open(&SchemaDeclaration::new(SEARCH_KIT_ID, recorded, vec![]))
            .unwrap();
        match check_sidecar_version(&storage, &sidecar) {
            Ok(version) => {
                assert!(!refused, "format {recorded} admitted");
                assert_eq!(version, recorded);
            }
            Err(err) => {
                assert!(refused, "format {recorded} refused: {err}");
                assert!(err.contains("newer"), "{err}");
            }
        }
    }
}
