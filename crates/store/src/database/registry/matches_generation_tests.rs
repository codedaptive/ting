// codechi:test zut
use super::matches_generation::matches_generation as matches;
use super::OwnLayerKey;
use crate::identity::{OwnGeneration, OwnGenerationInputs, RecordedIdentity};

#[test]
fn matches_generation() {
    for (case, recorded, folder, index, number, expected) in [
        ("record prefixed", r"\\?\C:\repo", r"C:\repo", "index", 1, true),
        ("generation", r"C:\repo", r"C:\repo", "index", 2, false),
        ("index folder", r"C:\repo", r"C:\repo", "other", 1, false),
        ("folder", r"C:\repo", r"C:\other", "index", 1, false),
    ] {
        let record = RecordedIdentity::Own {
            generation: OwnGeneration { folder: recorded.into(), index_folder: "index".into(), generation: 1 },
            inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
        };
        let key = OwnLayerKey { folder: folder.into(), index_folder: index.into() };
        assert_eq!(matches(&record, &key, number), expected, "{case}");
    }
}
