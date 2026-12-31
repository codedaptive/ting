// codechi:test zut

use std::path::Path;

use super::check_recorded_name::check_recorded_name;
use super::StoreError;
use crate::identity::{OwnGeneration, OwnGenerationInputs, RecordedIdentity};
use crate::location::IdentityName;

#[test]
fn check_recorded_name_normalizes_own_folders() {
    for (name_folder, recorded_folder, recorded_generation, compatible) in [
        (r"C:\x", r"\\?\C:\x", 3, true),
        (r"\\host\share\x", r"\\?\UNC\host\share\x", 3, true),
        (r"\\?\C:\x", r"C:\x", 3, true),
        (r"\\?\UNC\host\share\x", r"\\host\share\x", 3, true),
        (r"\\?\C:\x", r"\\?\C:\x", 3, true),
        (r"\\?\C:\x", r"C:\y", 3, false),
        (r"C:\x", r"C:\y", 3, false),
        (r"C:\x", r"C:\x", 4, false),
    ] {
        let name = IdentityName::Own(OwnGeneration {
            folder: name_folder.into(),
            index_folder: "index".into(),
            generation: 3,
        });
        let record = RecordedIdentity::Own {
            generation: OwnGeneration {
                folder: recorded_folder.into(),
                index_folder: "index".into(),
                generation: recorded_generation,
            },
            inputs: OwnGenerationInputs {
                scope_digest: "scope".into(),
                outside_inputs_digest: "outside".into(),
                sparse_membership: None,
            },
        };
        let result = check_recorded_name(Some(record), Path::new("store.db"), &name);
        if compatible {
            assert!(result.is_ok(), "{name_folder} / {recorded_folder}: {result:?}");
        } else {
            assert!(
                matches!(result, Err(StoreError::IncompatibleStore { .. })),
                "{name_folder} / {recorded_folder} generation {recorded_generation}: {result:?}"
            );
        }
    }
}
